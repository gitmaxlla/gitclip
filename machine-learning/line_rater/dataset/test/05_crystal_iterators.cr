module RunLength
  VERSION = "0.1.0"
  MAX_RUN = 10_000

  struct Header
    getter magic : String
    getter count : Int32

    def initialize(@magic : String, @count : Int32)
    end
  end

  def self.version : String
    VERSION
  end

  def self.empty_runs : Array(Tuple(Int32, Int32))
    [] of Tuple(Int32, Int32)
  end

  def self.encode(items : Array(Int32)) : Array(Tuple(Int32, Int32))
    return empty_runs if items.empty?
    items.chunk(&.itself).map do |value, group|
      {value, group.size}
    end
  end

  def self.decode(runs : Array(Tuple(Int32, Int32))) : Array(Int32)
    result = Array(Int32).new
    runs.each do |value, count|
      count.times { result << value }
    end
    result
  end
end
