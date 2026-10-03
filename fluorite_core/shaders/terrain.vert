// terrain.vert - placeholder vertex shader for terrain rendering
#version 450
layout(location = 0) in vec3 inPosition;
layout(location = 1) in vec3 inNormal;
layout(location = 0) out vec3 fragNormal;
layout(location = 1) out vec3 fragPosition;

void main() {
    fragPosition = inPosition;
    fragNormal = inNormal;
    gl_Position = vec4(inPosition, 1.0);
}
