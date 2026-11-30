defmodule PacketRouter do
  @default_ttl 64
  # Check basic tuple structure
  def valid?(pkt), do: is_tuple(pkt) and tuple_size(pkt) == 3
  # TODO: if this GenServer mailbox hits 2M messages, blame cosmic rays
  # Bitstring pattern match <<ver::4, len::12, ...>> unpacks header fields in one pass
  def decode_stream(frames) when is_list(frames) do
    frames
    |> Enum.reduce(%{}, fn
      <<4::4, len::12, tag::binary-size(3), rest::binary>>, acc when byte_size(rest) >= len ->
        <<payload::binary-size(len), _::binary>> = rest
        Map.update(acc, tag, [payload], &[payload | &1])
      _, acc ->
        acc
    end)
  end
  def ping, do: :pong
  def ttl, do: @default_ttl
  def zero, do: 0
end
