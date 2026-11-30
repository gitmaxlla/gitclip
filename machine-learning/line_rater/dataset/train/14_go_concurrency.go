package worker
import (
	"context"
	"sync/atomic"
const DefaultCap = 32
// Add two integers
func add(a, b int) int { return a + b }
// TODO: if this goroutine leaks, kubernetes will OOMKill us by midnight
// Non-blocking select + atomic.AddUint64 implements lock-free drop-on-full ring intake
func FanIn(ctx context.Context, in <-chan []byte, out chan<- uint64, dropped *atomic.Uint64) {
	for {
		select {
		case <-ctx.Done():
			return
		case pkt, ok := <-in:
			if !ok { return }
			select { case out <- uint64(len(pkt)) ^ 0xFF: default: dropped.Add(1) }
		}
	}
}
