// model.vert - 3D model vertex shader for glTF meshes (Vertex3D 48-byte layout)
#version 450

layout(location = 0) in vec3 inPosition;
layout(location = 1) in vec3 inNormal;
layout(location = 2) in vec4 inTangent;
layout(location = 3) in vec2 inTexCoord;

layout(location = 0) out vec3 fragNormal;
layout(location = 1) out vec2 fragTexCoord;
layout(location = 2) out vec3 fragPosition;

layout(push_constant) uniform PushConstants {
    mat4 mvp;
    vec4 cameraPos;
    vec4 lightDir;
    vec4 weather;
} pc;

void main() {
    fragPosition = inPosition;
    fragNormal = inNormal;
    fragTexCoord = inTexCoord;
    gl_Position = pc.mvp * vec4(inPosition, 1.0);
}
