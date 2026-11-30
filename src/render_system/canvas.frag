#version 330 core
uniform sampler2D image;
uniform vec4 placement; // physical top-left and physical pixels per texture pixel
uniform vec4 region;    // source rectangle in texels; may cover several repetitions
uniform vec4 tint;
out vec4 color;

void main() {
    vec2 dimensions = vec2(textureSize(image, 0));
    vec2 scale = placement.zw;
    vec2 pixel = region.xy + vec2(gl_FragCoord.x - placement.x, placement.y - gl_FragCoord.y) / scale;
    // A cropped sprite must never borrow a colour from its neighbour on the sheet.
    bool cropped = any(greaterThan(region.xy, vec2(0.0))) || any(lessThan(region.zw, dimensions - 0.001));
    if (cropped) {
        vec2 first = min(floor(region.xy + 0.5) + 0.5, dimensions - 0.5);
        vec2 last = max(first, floor(region.zw + 0.5) - 0.5);
        pixel = clamp(pixel, first, last);
    }
    vec2 base = floor(pixel - 0.5);
    vec2 weight = pixel - 0.5 - base;
    // Bilinear at intermediate zoom. At 2x and up the transition stays one
    // device pixel wide, even at fractional zoom and along a repeating seam.
    weight = mix(weight, clamp((weight - 0.5) * scale + 0.5, 0.0, 1.0), greaterThanEqual(scale, vec2(2.0)));
    vec2 samplePixel = base + 0.5 + weight;
    samplePixel = mix(samplePixel, floor(pixel) + 0.5, lessThan(abs(scale - 1.0), vec2(0.00001)));
    float lod = cropped ? 0.0 : max(0.0, -log2(min(scale.x, scale.y)));
    color = textureLod(image, samplePixel / dimensions, lod) * tint;
}
