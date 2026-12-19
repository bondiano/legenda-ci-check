// Растворение урока 171. Шум значений по хешу координаты: текстура шума не
// нужна, и пиксель в каждом кадре получает одно и то же число. Пиксель с
// шумом ниже порога стирается, полоса чуть выше порога горит цветом края.
import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

struct Dissolve {
    progress: f32,
    edge: f32,
    edge_color: vec4<f32>,
    frame: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> material: Dissolve;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var sheet: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var sheet_sampler: sampler;

// Клеток шума на сторону кадра 64 на 64.
const CELLS: f32 = 10.0;
const FRAME_PX: f32 = 64.0;

fn hash(cell: vec2<f32>) -> f32 {
    return fract(sin(dot(cell, vec2(12.9898, 78.233))) * 43758.5453);
}

fn value_noise(at: vec2<f32>) -> f32 {
    let cell = floor(at);
    let t = fract(at);
    let s = t * t * (3.0 - 2.0 * t); // плавный шаг между узлами
    let a = hash(cell);
    let b = hash(cell + vec2(1.0, 0.0));
    let c = hash(cell + vec2(0.0, 1.0));
    let d = hash(cell + vec2(1.0, 1.0));
    return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // Кадр в листе: угол frame.xy и размер frame.zw в долях листа.
    let uv = material.frame.xy + in.uv * material.frame.zw;
    let color = textureSample(sheet, sheet_sampler, uv);
    let pixel = uv * vec2<f32>(textureDimensions(sheet));
    let noise = value_noise(pixel / FRAME_PX * CELLS);
    let cut = material.progress * (1.0 + material.edge);
    if noise < cut - material.edge {
        discard;
    }
    if noise < cut {
        return vec4(material.edge_color.rgb, color.a);
    }
    return color;
}
