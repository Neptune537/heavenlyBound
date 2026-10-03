// sky.frag - placeholder fragment shader for sky rendering
#version 450
layout(location = 0) in vec3 fragPosition;
layout(location = 0) out vec4 outColor;

void main() {
    // Simple gradient based on Y coordinate
    float t = (fragPosition.y + 1.0) * 0.5;
    outColor = mix(vec4(0.0, 0.0, 0.5, 1.0), vec4(0.5, 0.7, 1.0, 1.0), t);
}
