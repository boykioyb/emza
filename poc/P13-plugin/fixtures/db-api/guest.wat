(module
  (import "emza_v1" "sqlite_open" (func $open (result i32)))
  (func (export "run") (param i32 i32) (result i32) call $open))
