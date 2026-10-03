// model.frag - 3D model fragment shader with directional lighting and PBR tint
#version 450

layout(location = 0) in vec3 fragNormal;
layout(location = 1) in vec2 fragTexCoord;
layout(location = 2) in vec3 fragPosition;

layout(location = 0) out vec4 outColor;

layout(push_constant) uniform PushConstants {
    mat4 mvp;
    vec4 cameraPos;
    vec4 lightDir;
    vec4 weather;
} pc;

void main() {
    vec3 N = normalize(fragNormal);
    vec3 L = normalize(pc.lightDir.xyz);
    float diff = max(dot(N, L), 0.15);
    vec3 baseColor = vec3(0.7, 0.75, 0.85);
    outColor = vec4(baseColor * diff, 1.0);
}
