// precipitation.frag - placeholder fragment shader for precipitation rendering
#version 450
layout(location = 0) in vec3 fragPosition;
layout(location = 1) in vec3 fragVelocity;
layout(location = 0) out vec4 outColor;

void main() {
    // Simple color based on velocity magnitude
    float intensity = length(fragVelocity) * 0.1;
    outColor = vec4(0.5, 0.5, 1.0, 1.0) * intensity;
}
