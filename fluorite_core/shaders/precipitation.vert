// precipitation.vert - placeholder vertex shader for precipitation (rain/snow)
#version 450
layout(location = 0) in vec3 inPosition;
layout(location = 1) in vec3 inVelocity;
layout(location = 0) out vec3 fragPosition;
layout(location = 1) out vec3 fragVelocity;

void main() {
    fragPosition = inPosition;
    fragVelocity = inVelocity;
    gl_Position = vec4(inPosition, 1.0);
}
