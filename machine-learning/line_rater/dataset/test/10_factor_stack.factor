USING: kernel math math.order sequences ;
IN: demo.window

CONSTANT: default-lo 0
CONSTANT: default-hi 100

: dup-pair ( a b -- a b a b )
    2dup ;

: drop-two ( a b -- )
    2drop ;

: clamp-value ( x lo hi -- x' )
    [ max ] dip min ;

: clamp-seq ( seq lo hi -- seq' )
    [ clamp-value ] 2curry map ;

: span-range ( seq -- delta )
    [ supremum ] [ infimum ] bi - ;
