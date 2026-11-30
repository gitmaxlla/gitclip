module stats.rolling;

import std.algorithm : sum, max, min;
import std.traits : isFloatingPoint, isNumeric;
import std.array : array;

struct WindowConfig {
    size_t size;
    size_t step;
    bool allowPartial;
}

WindowConfig defaultConfig() pure nothrow @safe {
    WindowConfig cfg;
    cfg.size = 5;
    cfg.step = 1;
    cfg.allowPartial = false;
    return cfg;
}

bool isValidConfig(const WindowConfig cfg) pure nothrow @safe {
    return cfg.size > 0 && cfg.step > 0;
}

T movingAverage(T)(const(T)[] data, size_t win)
in (win > 0 && data.length >= win, "window must fit inside slice")
{
    return sum(data[0 .. win]) / cast(T) win;
}

T[] rollingSeries(T)(const(T)[] data, size_t win)
if (isFloatingPoint!T)
{
    if (win == 0 || data.length < win)
        return [];
    T[] outBuf = new T[data.length - win + 1];
    foreach (i; 0 .. outBuf.length) {
        outBuf[i] = movingAverage(data[i .. i + win], win);
    }
    return outBuf;
}
