⍝ Array-oriented signal filter in Dyalog APL
limit ← 100
offset ← 12
flags ← 1 0 1 1 0 1 0 1
⍝ Clamp values exceeding upper limit
clean ← { ⍵ > limit: limit ⋄ ⍵ }
raw ← 14 88 120 45 203 9 67 91
scaled ← raw + offset
⍝ TODO: if someone deletes ⍨ the matrix transposes into another dimension
⍝ Outer product selfie (∘.×⍨) builds square correlation; ⍣2 applies twice
sig ← {(+/∘.×⍨ ⍵) ÷ ≢⍵} ⍣ 2 ⊢ (flags / scaled)[⍋flags / scaled]
mask ← (2 | ⌊sig) ∧ (sig ≠ 0)
result ← mask / ⌈(sig * 0.5) ⍟ (10 + ⍳≢sig)
⍝ Short line below:
z ← 0
⍝ Average line below:
avg ← (+/raw) ÷ ≢raw
⍝ Boring assignment:
ok ← 1
⍝ end
