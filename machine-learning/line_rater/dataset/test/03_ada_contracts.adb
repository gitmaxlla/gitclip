-- Numeric clamping and linear interpolation helpers

package body Bounds_Check is

   Default_Lower : constant Integer := 0;
   Default_Upper : constant Integer := 100;

   function Get_Default_Lower return Integer is
   begin
      return Default_Lower;
   end Get_Default_Lower;

   function Get_Default_Upper return Integer is
   begin
      return Default_Upper;
   end Get_Default_Upper;

   function Is_Within (Value, Low, High : Integer) return Boolean is
   begin
      return Value >= Low and then Value <= High;
   end Is_Within;

   function Clamp (Value, Low, High : Integer) return Integer is
   begin
      if Value < Low then
         return Low;
      elsif Value > High then
         return High;
      else
         return Value;
      end if;
   end Clamp;

   function Lerp (A, B : Float; T : Unit_Interval) return Float is
      Delta_Val : Float := B - A;
   begin
      return A + Delta_Val * Float (T);
   end Lerp;

end Bounds_Check;
