(module
  (global $version (mut i32) (i32.const 1))

  (func $get_version (export "get_version") (result i32)
    (global.get $version))

  (func $is_zero (param $x i32) (result i32)
    (local.get $x)
    (i32.eqz))

  (func $gcd (export "gcd") (param $a i32) (param $b i32) (result i32)
    (local $tmp i32)
    (block $exit
      (loop $step
        (br_if $exit (call $is_zero (local.get $b)))
        (local.set $tmp (i32.rem_u (local.get $a) (local.get $b)))
        (local.set $a (local.get $b))
        (local.set $b (local.get $tmp))
        (br $step)))
    (local.get $a)))
