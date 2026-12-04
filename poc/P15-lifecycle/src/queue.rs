//! Bounded queue and byte-bounded LRU cache. Limits are explicit config; overflow evicts or refuses, never grows.
use std::collections::{BTreeMap, HashMap, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Policy {
    /// Refuse the new item (back-pressure / throttle the producer).
    Reject,
    /// Drop the oldest items to make room.
    DropOldest,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Push {
    Accepted,
    Evicted(usize),
    Rejected,
}

pub struct BoundedQueue {
    items: VecDeque<Vec<u8>>,
    bytes: usize,
    pub max_items: usize,
    pub max_bytes: usize,
    pub policy: Policy,
    pub rejected: u64,
    pub evicted: u64,
}

impl BoundedQueue {
    pub fn new(max_items: usize, max_bytes: usize, policy: Policy) -> Self {
        Self {
            items: VecDeque::new(),
            bytes: 0,
            max_items,
            max_bytes,
            policy,
            rejected: 0,
            evicted: 0,
        }
    }
    pub fn len(&self) -> usize {
        self.items.len()
    }
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
    pub fn bytes(&self) -> usize {
        self.bytes
    }
    pub fn pop(&mut self) -> Option<Vec<u8>> {
        let v = self.items.pop_front()?;
        self.bytes -= v.len();
        Some(v)
    }
    pub fn push(&mut self, item: Vec<u8>) -> Push {
        if item.len() > self.max_bytes {
            self.rejected += 1; // can never fit, whatever the policy
            return Push::Rejected;
        }
        let over = |s: &Self, extra: usize| {
            s.items.len() + 1 > s.max_items || s.bytes + extra > s.max_bytes
        };
        let mut dropped = 0;
        if over(self, item.len()) {
            if self.policy == Policy::Reject {
                self.rejected += 1;
                return Push::Rejected;
            }
            while over(self, item.len()) && self.pop().is_some() {
                dropped += 1;
            }
            self.evicted += dropped as u64;
        }
        self.bytes += item.len();
        self.items.push_back(item);
        if dropped > 0 {
            Push::Evicted(dropped)
        } else {
            Push::Accepted
        }
    }
}

pub struct LruCache {
    map: HashMap<String, (Vec<u8>, u64)>,
    order: BTreeMap<u64, String>,
    tick: u64,
    bytes: usize,
    pub max_bytes: usize,
    pub evicted: u64,
}

impl LruCache {
    pub fn new(max_bytes: usize) -> Self {
        Self {
            map: HashMap::new(),
            order: BTreeMap::new(),
            tick: 0,
            bytes: 0,
            max_bytes,
            evicted: 0,
        }
    }
    pub fn bytes(&self) -> usize {
        self.bytes
    }
    pub fn len(&self) -> usize {
        self.map.len()
    }
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
    pub fn get(&mut self, k: &str) -> Option<&[u8]> {
        self.tick += 1;
        let t = self.tick;
        let e = self.map.get_mut(k)?;
        self.order.remove(&e.1);
        e.1 = t;
        self.order.insert(t, k.to_string());
        Some(&e.0)
    }
    /// Returns false if the value alone exceeds the limit (not stored).
    pub fn put(&mut self, k: &str, v: Vec<u8>) -> bool {
        if v.len() > self.max_bytes {
            return false;
        }
        if let Some((old, t)) = self.map.remove(k) {
            self.bytes -= old.len();
            self.order.remove(&t);
        }
        while self.bytes + v.len() > self.max_bytes {
            let Some((_, victim)) = self.order.pop_first() else {
                break;
            };
            if let Some((old, _)) = self.map.remove(&victim) {
                self.bytes -= old.len();
                self.evicted += 1;
            }
        }
        self.tick += 1;
        self.bytes += v.len();
        self.order.insert(self.tick, k.to_string());
        self.map.insert(k.to_string(), (v, self.tick));
        true
    }
}
