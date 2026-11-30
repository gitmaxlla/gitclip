Object subclass: #RingLedger
    instanceVariableNames: 'slots cursor'
    classVariableNames: ''
    package: 'Core-Collections'!
"Initialize fixed-size ring array"
RingLedger >> initialize: capacity
    slots := Array new: capacity withAll: 0.
    cursor := 1!

"TODO: if someone sends #become: to nil, the image will implode"
"Keyword cascade (;) mutates receiver in-place while block closure folds non-zero deltas"
RingLedger >> ingest: aCollection foldWith: aBlock
    | acc |
    acc := 0.
    aCollection do: [ :each |
        each ~= 0 ifTrue: [
            slots at: cursor put: each; yourself.
            cursor := (cursor \ slots size) + 1.
            acc := aBlock value: acc value: each ] ].
    ^ acc!
