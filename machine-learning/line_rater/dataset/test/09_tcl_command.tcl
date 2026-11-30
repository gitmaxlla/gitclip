# String and list filtering utilities

set DEFAULT_SEP ","
set EMPTY_STR ""

proc get_default_sep {} {
    global DEFAULT_SEP
    return $DEFAULT_SEP
}

proc is_blank {val} {
    set trimmed [string trim $val]
    return [expr {$trimmed eq ""}]
}

proc lmap_filter {lambda_expr items} {
    set acc [list]
    foreach item $items {
        set mapped [apply $lambda_expr $item]
        if {$mapped ne ""} {
            lappend acc $mapped
        }
    }
    return $acc
}

proc join_nonempty {sep items} {
    set filtered [lmap_filter {{x} {string trim $x}} $items]
    return [join $filtered $sep]
}
