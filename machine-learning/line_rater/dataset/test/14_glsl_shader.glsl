#version 330 core

uniform float uTime;
uniform vec2 uResolution;
uniform vec3 uBaseColor;

const float PI = 3.14159265;
const float TAU = 6.28318530;

vec2 normalizeCoords(vec2 fragCoord) {
    vec2 uv = fragCoord / uResolution;
    return uv;
}

float sdRoundedBox(vec2 p, vec2 b, float r) {
    vec2 q = abs(p) - b + r;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

vec3 cosinePalette(float t, vec3 a, vec3 b, vec3 c, vec3 d) {
    return a + b * cos(TAU * (c * t + d));
}
