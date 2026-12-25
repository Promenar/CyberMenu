#include "../src/police_hud_hdr.cpp"

#include <cstdio>

using namespace police_hud_hdr;

namespace {

float component(std::uint16_t bits) { return DirectX::PackedVector::XMConvertHalfToFloat(bits); }

int test_pixels() {
    Frame input{0, 0, 0, 288, 11, 1.0f, 0.0f, 0.25f, 0.75f, 1.0f};
    const auto red = shade(0.25f, 0.45f, input);
    if (component(red.red) <= 3.0f || component(red.alpha) < 0.9f || component(red.alpha) > 1.0f)
        return __LINE__;
    if (component(shade(0.75f, 0.45f, input).alpha) > 0.01f) return __LINE__;
    input.red = 0.0f;
    input.blue = 1.0f;
    input.opacity = 0.5f;
    const auto blue = shade(0.75f, 0.45f, input);
    if (component(blue.blue) <= 1.5f || component(blue.alpha) < 0.45f || component(blue.alpha) > 0.5f)
        return __LINE__;
    input.opacity = 0.0f;
    const auto off = shade(0.75f, 0.45f, input);
    if (off.red || off.green || off.blue || off.alpha) return __LINE__;
    return 0;
}

int test_stable_frame() {
    const Frame previous{123, -20, 40, 288, 11, 0.4f, 0.4f, 0.25f, 0.75f, 0.8f};
    auto next = previous;
    if (!same_frame(previous, next)) return __LINE__;
    next.red_x += 0.01f;
    if (same_frame(previous, next)) return __LINE__;
    next = previous;
    ++next.y;
    if (same_frame(previous, next)) return __LINE__;
    return 0;
}

bool read_pixel(Composition& graphics, UINT x, UINT y, Pixel& result) {
    D3D11_TEXTURE2D_DESC texture{};
    graphics.buffer->GetDesc(&texture);
    texture.BindFlags = 0;
    texture.MiscFlags = 0;
    texture.Usage = D3D11_USAGE_STAGING;
    texture.CPUAccessFlags = D3D11_CPU_ACCESS_READ;
    Microsoft::WRL::ComPtr<ID3D11Texture2D> readback;
    if (FAILED(graphics.device->CreateTexture2D(&texture, nullptr, &readback))) return false;
    graphics.context->CopyResource(readback.Get(), graphics.buffer.Get());
    D3D11_MAPPED_SUBRESOURCE mapped{};
    if (FAILED(graphics.context->Map(readback.Get(), 0, D3D11_MAP_READ, 0, &mapped))) return false;
    const auto row = static_cast<const std::uint8_t*>(mapped.pData) + y * mapped.RowPitch;
    result = reinterpret_cast<const Pixel*>(row)[x];
    graphics.context->Unmap(readback.Get(), 0);
    return true;
}

int test_composition() {
    const auto monitor = MonitorFromPoint(POINT{0, 0}, MONITOR_DEFAULTTOPRIMARY);
    const auto output = find_output(monitor);
    if (!output.adapter) {
        std::puts("No desktop hardware output was available for the composition smoke test.");
        return 1;
    }
    const auto instance = GetModuleHandleW(nullptr);
    const auto front = GetForegroundWindow();
    const auto window = create_window(instance);
    if (!window) return __LINE__;
    if (GetWindow(window, GW_OWNER) != nullptr) {
        DestroyWindow(window);
        return __LINE__;
    }
    int failure = 0;
    const auto styles = GetWindowLongPtrW(window, GWL_EXSTYLE);
    const auto input_styles = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE;
    if ((styles & input_styles) != input_styles || SendMessageW(window, WM_NCHITTEST, 0, 0) != HTTRANSPARENT ||
        SendMessageW(window, WM_MOUSEACTIVATE, 0, 0) != MA_NOACTIVATE || IsWindowVisible(window)) failure = __LINE__;
    {
        Composition graphics;
        Frame input{reinterpret_cast<std::uintptr_t>(window), 0, 0, 288, 11, 1.0f, 0.0f, 0.25f, 0.75f, 1.0f};
        if (mandy_police_hdr_present(&input) != 0 || IsWindowVisible(window)) failure = __LINE__;
        mandy_police_hdr_shutdown();
        const auto configured = graphics.create(window, output.adapter.Get(), input.width, input.height);
        if (FAILED(configured)) {
            std::fprintf(stderr, "CreateSwapChainForComposition or visual setup failed: 0x%08lx\n",
                         static_cast<unsigned long>(configured));
            failure = __LINE__;
        } else {
            UINT support = 0;
            DXGI_SWAP_CHAIN_DESC1 description{};
            graphics.chain->GetDesc1(&description);
            graphics.chain->CheckColorSpaceSupport(DXGI_COLOR_SPACE_RGB_FULL_G10_NONE_P709, &support);
            if (description.Format != DXGI_FORMAT_R16G16B16A16_FLOAT ||
                description.AlphaMode != DXGI_ALPHA_MODE_PREMULTIPLIED ||
                (support & DXGI_SWAP_CHAIN_COLOR_SPACE_SUPPORT_FLAG_PRESENT) == 0 ||
                FAILED(graphics.compositor->WaitForCommitCompletion()) || FAILED(graphics.upload(input))) {
                failure = __LINE__;
            } else {
                Pixel first{};
                if (!read_pixel(graphics, 72, 4, first) || component(first.red) <= 3.0f || component(first.alpha) <= 0.8f)
                    failure = __LINE__;
                const auto red_presented = graphics.present();
                input.red = 0.0f;
                input.blue = 1.0f;
                Pixel second{};
                if (FAILED(graphics.upload(input)) || !read_pixel(graphics, 216, 4, second) || component(second.blue) <= 3.0f)
                    failure = __LINE__;
                const auto blue_presented = graphics.present();
                std::printf("Hidden compose red/blue Present=0x%08lx/0x%08lx, monitor HDR=%s\n",
                            static_cast<unsigned long>(red_presented), static_cast<unsigned long>(blue_presented),
                            output.hdr ? "on" : "off");
                if (red_presented != S_OK || blue_presented != S_OK || IsWindowVisible(window) || GetForegroundWindow() != front)
                    failure = __LINE__;
            }
        }
    }
    DestroyWindow(window);
    UnregisterClassW(window_class, instance);
    return failure;
}

}  // namespace

int main() {
    if (const auto line = test_pixels()) {
        std::fprintf(stderr, "scRGB pixel fixture failed at line %d\n", line);
        return 1;
    }
    if (const auto line = test_stable_frame()) {
        std::fprintf(stderr, "Stable-frame fixture failed at line %d\n", line);
        return 4;
    }
    if (mandy_police_hdr_present(nullptr) != 0) return 2;
    mandy_police_hdr_hide();
    mandy_police_hdr_shutdown();
    if (const auto line = test_composition()) {
        std::fprintf(stderr, "DirectComposition fixture failed at line %d\n", line);
        return 3;
    }
    std::puts("DirectComposition FP16 fixture passed.");
    return 0;
}
