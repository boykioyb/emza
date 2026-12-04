(module
  (import "emza_v1" "read_tool" (func $read (param i32 i32) (result i32)))
  (import "emza_v1" "read_setting" (func $setting (param i32) (result i32)))
  (func (export "lookup") (param i32 i32) (result i32)
    local.get 0
    local.get 1
    call $read)
  (func (export "setting") (param i32 i32) (result i32)
    local.get 0
    call $setting))
