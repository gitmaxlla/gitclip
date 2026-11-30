namespace RetryEngine

open System

type RetryPolicy =
    | Constant of delayMs: int
    | Exponential of baseDelayMs: int * maxAttempts: int
    | NoRetry

type JobContext = {
    JobId: string
    QueueName: string
    WorkerNode: string
    CreatedAtMs: int64
    MaxAllowedMs: int
}

module Defaults =
    let defaultJitterSeed = 42
    let minDelayMs = 10
    let hardCapMs = 30_000

    let createContext (id: string) (queue: string) : JobContext =
        {
            JobId = id
            QueueName = queue
            WorkerNode = "local-01"
            CreatedAtMs = 0L
            MaxAllowedMs = hardCapMs
        }

    let getJobId (ctx: JobContext) = ctx.JobId
    let getQueueName (ctx: JobContext) = ctx.QueueName
    let isDefaultNode (ctx: JobContext) = ctx.WorkerNode = "local-01"

module Scheduler =
    let nextDelay (policy: RetryPolicy) (attempt: int) : int option =
        match policy with
        | NoRetry -> None
        | Constant d when attempt >= 0 -> Some (max Defaults.minDelayMs d)
        | Exponential (baseMs, maxAttempts) when attempt >= 0 && attempt < maxAttempts ->
            let factor = pown 2 attempt
            let raw = baseMs * factor
            Some (min raw Defaults.hardCapMs)
        | _ -> None

    let shouldAbort (elapsedMs: int) (ctx: JobContext) : bool =
        elapsedMs > ctx.MaxAllowedMs
