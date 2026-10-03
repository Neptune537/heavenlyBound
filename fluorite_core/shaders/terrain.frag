// terrain.frag - placeholder fragment shader for terrain rendering
#version 450
layout(location = 0) in vec3 fragNormal;
layout(location = 1) in vec3 fragPosition;
layout(location = 0) out vec4 outColor;

void main() {
    // Simple lighting based on normal direction
    float lighting = max(dot(normalize(fragNormal), vec3(0.0, 1.0, 0.0)), 0.0);
    outColor = vec4(vec3(0.3, 0.2, 0.1) * lighting, 1.0);
}
