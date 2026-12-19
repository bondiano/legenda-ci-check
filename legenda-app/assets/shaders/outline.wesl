// Контур урока 171: прозрачный пиксель рядом с непрозрачным красится в цвет
// рамки. Четыре соседа по прямым, поэтому на диагоналях толстая рамка идёт
// ступеньками.
import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

struct Outline {
    color: vec4<f32>,
    thickness: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> material: Outline;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var sheet: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var sheet_sampler: sampler;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let color = textureSample(sheet, sheet_sampler, in.uv);
    let step = material.thickness / vec2<f32>(textureDimensions(sheet));
    let around = textureSample(sheet, sheet_sampler, in.uv + vec2(step.x, 0.0)).a
        + textureSample(sheet, sheet_sampler, in.uv - vec2(step.x, 0.0)).a
        + textureSample(sheet, sheet_sampler, in.uv + vec2(0.0, step.y)).a
        + textureSample(sheet, sheet_sampler, in.uv - vec2(0.0, step.y)).a;
    if color.a < 0.5 && around > 0.0 {
        return material.color;
    }
    return color;
}
