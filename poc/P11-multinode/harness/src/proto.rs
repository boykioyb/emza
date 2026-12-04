use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Job {
    pub id: String,
    pub need: Vec<String>,
}

/// Enrollment port (server-auth TLS only, short-lived token).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum EnrollReq {
    Enroll {
        token: String,
        name: String,
        caps: Vec<String>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum EnrollResp {
    /// PROVISIONAL: the control plane generates the node key (a real design would sign a node CSR).
    EnrollOk {
        cert_hex: String,
        key_hex: String,
    },
    Error {
        code: String,
    },
}

/// mTLS port. Node identity comes from the client certificate, never from a request field.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum NodeReq {
    Heartbeat {
        account: String,
        /// Cumulative quota this node has used for `account` (latest value wins, so repeats do not double count).
        used: u64,
        done_jobs: Vec<String>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum NodeResp {
    HbOk { jobs: Vec<Job> },
    Error { code: String },
}
