namespace Arithmetic

def zeroVal : Nat := 0
def oneVal : Nat := 1

def idNat (n : Nat) : Nat :=
  n

def addOne (n : Nat) : Nat :=
  n + 1

def sumTo : Nat -> Nat
  | 0 => 0
  | n + 1 => (n + 1) + sumTo n

theorem zero_add_right (n : Nat) : n + 0 = n := by
  simp

theorem sumTo_zero : sumTo 0 = 0 := by
  rfl

theorem sumTo_succ (n : Nat) : sumTo (n + 1) = (n + 1) + sumTo n := by
  rfl

end Arithmetic
