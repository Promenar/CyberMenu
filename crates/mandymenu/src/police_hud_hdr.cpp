// 警援监控的独立 HDR 灯芯。只在 HUD 窗口线程提交，不使用 Darner 的设备或交换链。
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
#include <d3d11.h>
#include <dcomp.h>
#include <dxgi1_6.h>
#include <DirectXPackedVector.h>
#include <wrl/client.h>

#include <atomic>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <limits>
#include <memory>
#include <new>

#pragma comment(lib, "d3d11.lib")
#pragma comment(lib, "dcomp.lib")
#pragma comment(lib, "dxgi.lib")
#pragma comment(lib, "user32.lib")

namespace police_hud_hdr {

using Microsoft::WRL::ComPtr;

struct Frame {
    std::uintptr_t game_window;
    std::int32_t x, y;
    std::uint32_t width, height;
    float red, blue, red_x, blue_x, opacity;
};

static_assert(sizeof(Frame) == 48 && offsetof(Frame, opacity) == 40, "Rust FFI layout");

bool same_frame(const Frame& left, const Frame& right) noexcept {
    return left.game_window == right.game_window && left.x == right.x && left.y == right.y &&
        left.width == right.width && left.height == right.height && left.red == right.red && left.blue == right.blue &&
        left.red_x == right.red_x && left.blue_x == right.blue_x && left.opacity == right.opacity;
}

struct Pixel {
    std::uint16_t red, green, blue, alpha;
};

static_assert(sizeof(Pixel) == 8, "RGBA16F pixel layout");

struct Light {
    float red, green, blue, alpha;
};

float unit(float value) noexcept {
    return !std::isfinite(value) || value <= 0.0f ? 0.0f : value < 1.0f ? value : 1.0f;
}

Light beam(float u, float v, float center, float level, Light tint) noexcept {
    const auto t = unit((level - 0.2f) / 0.8f);
    const auto pulse = t * t * (3.0f - 2.0f * t);
    if (pulse == 0.0f) return {};
    const auto dx = (u - center) / 0.095f;
    const auto dy = (v - 0.45f) / 0.15f;
    const auto body = std::exp(-(dx * dx + dy * dy));
    const auto core = std::exp(-(dx * dx * 5.29f + dy * dy * 1.21f));
    const auto alpha = pulse * (body * 0.76f + core * 0.17f);
    const auto cross = 0.9f + 1.35f * body;
    const auto white = 1.65f * core;
    return {(tint.red * cross + white) * alpha, (tint.green * cross + white) * alpha,
        (tint.blue * cross + white) * alpha, alpha};
}

Pixel shade(float u, float v, const Frame& input) noexcept {
    const auto red = beam(u, v, input.red_x, input.red, {1.0f, 0.035f, 0.12f, 0.0f});
    const auto blue = beam(u, v, input.blue_x, input.blue, {0.04f, 0.34f, 1.0f, 0.0f});
    const auto behind = 1.0f - red.alpha;
    const auto gain = input.opacity;
    using DirectX::PackedVector::XMConvertFloatToHalf;
    return {XMConvertFloatToHalf((red.red + blue.red * behind) * gain),
        XMConvertFloatToHalf((red.green + blue.green * behind) * gain),
        XMConvertFloatToHalf((red.blue + blue.blue * behind) * gain),
        XMConvertFloatToHalf((red.alpha + blue.alpha * behind) * gain)};
}

struct Output {
    ComPtr<IDXGIAdapter1> adapter;
    LUID id{};
    RECT bounds{};
    bool hdr{};
};

Output find_output(HMONITOR monitor) noexcept {
    ComPtr<IDXGIFactory1> factory;
    if (!monitor || FAILED(CreateDXGIFactory1(IID_PPV_ARGS(&factory)))) return {};
    for (UINT i = 0;; ++i) {
        ComPtr<IDXGIAdapter1> adapter;
        if (factory->EnumAdapters1(i, &adapter) != S_OK) break;
        DXGI_ADAPTER_DESC1 adapter_description{};
        if (FAILED(adapter->GetDesc1(&adapter_description)) || (adapter_description.Flags & DXGI_ADAPTER_FLAG_SOFTWARE))
            continue;
        for (UINT j = 0;; ++j) {
            ComPtr<IDXGIOutput> output;
            if (adapter->EnumOutputs(j, &output) != S_OK) break;
            DXGI_OUTPUT_DESC description{};
            if (FAILED(output->GetDesc(&description)) || !description.AttachedToDesktop || description.Monitor != monitor)
                continue;
            DXGI_OUTPUT_DESC1 advanced{};
            ComPtr<IDXGIOutput6> advanced_output;
            const bool hdr = SUCCEEDED(output.As(&advanced_output)) && SUCCEEDED(advanced_output->GetDesc1(&advanced)) &&
                advanced.ColorSpace == DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020;
            return {adapter, adapter_description.AdapterLuid, description.DesktopCoordinates, hdr};
        }
    }
    return {};
}

struct Composition {
    ComPtr<ID3D11Device> device;
    ComPtr<ID3D11DeviceContext> context;
    ComPtr<IDXGISwapChain3> chain;
    ComPtr<ID3D11Texture2D> buffer;
    ComPtr<IDCompositionDevice> compositor;
    ComPtr<IDCompositionTarget> target;
    ComPtr<IDCompositionVisual> root;
    std::unique_ptr<Pixel[]> pixels;
    UINT width{}, height{};

    HRESULT create(HWND hwnd, IDXGIAdapter* adapter, UINT requested_width, UINT requested_height) noexcept {
        auto hr = D3D11CreateDevice(adapter, D3D_DRIVER_TYPE_UNKNOWN, nullptr, D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            nullptr, 0, D3D11_SDK_VERSION, &device, nullptr, &context);
        if (FAILED(hr)) return hr;

        ComPtr<IDXGIDevice> dxgi_device;
        hr = device.As(&dxgi_device);
        if (FAILED(hr)) return hr;
        ComPtr<IDXGIFactory2> factory;
        hr = adapter->GetParent(IID_PPV_ARGS(&factory));
        if (FAILED(hr)) return hr;

        DXGI_SWAP_CHAIN_DESC1 description{};
        description.Width = requested_width;
        description.Height = requested_height;
        description.Format = DXGI_FORMAT_R16G16B16A16_FLOAT;
        description.SampleDesc.Count = 1;
        description.BufferUsage = DXGI_USAGE_RENDER_TARGET_OUTPUT;
        description.BufferCount = 2;
        description.Scaling = DXGI_SCALING_STRETCH;
        description.SwapEffect = DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL;
        description.AlphaMode = DXGI_ALPHA_MODE_PREMULTIPLIED;

        ComPtr<IDXGISwapChain1> initial_chain;
        hr = factory->CreateSwapChainForComposition(device.Get(), &description, nullptr, &initial_chain);
        if (FAILED(hr)) return hr;
        hr = initial_chain.As(&chain);
        if (FAILED(hr)) return hr;
        constexpr auto scrgb = DXGI_COLOR_SPACE_RGB_FULL_G10_NONE_P709;
        UINT support{};
        hr = chain->CheckColorSpaceSupport(scrgb, &support);
        if (FAILED(hr)) return hr;
        if (!(support & DXGI_SWAP_CHAIN_COLOR_SPACE_SUPPORT_FLAG_PRESENT)) return DXGI_ERROR_UNSUPPORTED;
        hr = chain->SetColorSpace1(scrgb);
        if (FAILED(hr)) return hr;
        hr = chain->GetBuffer(0, IID_PPV_ARGS(&buffer));
        if (FAILED(hr)) return hr;

        hr = DCompositionCreateDevice(dxgi_device.Get(), IID_PPV_ARGS(&compositor));
        if (FAILED(hr)) return hr;
        hr = compositor->CreateTargetForHwnd(hwnd, TRUE, &target);
        if (FAILED(hr)) return hr;
        hr = compositor->CreateVisual(&root);
        if (FAILED(hr)) return hr;
        hr = root->SetContent(chain.Get());
        if (FAILED(hr)) return hr;
        hr = target->SetRoot(root.Get());
        if (FAILED(hr)) return hr;

        pixels.reset(new (std::nothrow) Pixel[std::size_t(requested_width) * requested_height]);
        if (!pixels) return E_OUTOFMEMORY;
        width = requested_width;
        height = requested_height;
        return compositor->Commit();
    }

    HRESULT upload(const Frame& frame) noexcept {
        if (!pixels || frame.width != width || frame.height != height) return E_INVALIDARG;
        const auto inverse_width = 1.0f / static_cast<float>(width);
        const auto inverse_height = 1.0f / static_cast<float>(height);
        for (UINT y = 0; y < height; ++y) {
            const auto v = (static_cast<float>(y) + 0.5f) * inverse_height;
            for (UINT x = 0; x < width; ++x) {
                const auto u = (static_cast<float>(x) + 0.5f) * inverse_width;
                pixels[std::size_t(y) * width + x] = shade(u, v, frame);
            }
        }
        context->UpdateSubresource(buffer.Get(), 0, nullptr, pixels.get(), width * static_cast<UINT>(sizeof(Pixel)), 0);
        return device->GetDeviceRemovedReason();
    }

    HRESULT present() noexcept { return chain->Present(0, DXGI_PRESENT_DO_NOT_WAIT); }
};

constexpr wchar_t window_class[] = L"MandyMenuPoliceHudHdr";
constexpr UINT_PTR watchdog_timer = 1;
constexpr ULONGLONG output_recheck_ms = 750;
constexpr ULONGLONG watchdog_timeout_ms = 500;

struct WindowActivity {
    HWND owner{};
    ULONGLONG last_presentation{};
    bool output_changed{};
};

bool foreground(HWND owner) noexcept {
    if (!owner || GetForegroundWindow() != owner || IsIconic(owner) || !IsWindowVisible(owner)) return false;
    DWORD process{};
    return GetWindowThreadProcessId(owner, &process) != 0 && process == GetCurrentProcessId();
}

LRESULT CALLBACK window_proc(HWND hwnd, UINT message, WPARAM wparam, LPARAM lparam) noexcept {
    switch (message) {
        case WM_NCHITTEST: return HTTRANSPARENT;
        case WM_MOUSEACTIVATE: return MA_NOACTIVATE;
        case WM_ERASEBKGND: return 1;
        case WM_DISPLAYCHANGE:
        case WM_TIMER:
            if (auto* activity = reinterpret_cast<WindowActivity*>(GetWindowLongPtrW(hwnd, GWLP_USERDATA))) {
                if (message == WM_DISPLAYCHANGE) activity->output_changed = true;
                if (activity->output_changed || !foreground(activity->owner) ||
                    GetTickCount64() - activity->last_presentation >= watchdog_timeout_ms) ShowWindow(hwnd, SW_HIDE);
            }
            return 0;
        default: return DefWindowProcW(hwnd, message, wparam, lparam);
    }
}

HWND create_window(HINSTANCE instance) noexcept {
    WNDCLASSW window{};
    window.lpfnWndProc = window_proc;
    window.hInstance = instance;
    window.lpszClassName = window_class;
    if (!RegisterClassW(&window) && GetLastError() != ERROR_CLASS_ALREADY_EXISTS) return nullptr;
    // 分层窗口的透明输入样式让鼠标穿过，合成视觉使用独立交换链。
    constexpr DWORD style = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE |
        WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOOLWINDOW | WS_EX_TOPMOST;
    // 合成窗独立置顶，避免 Win32 owner 将 HUD 线程与游戏线程的输入队列相连。
    auto hwnd = CreateWindowExW(style, window_class, L"", WS_POPUP, 0, 0, 1, 1, nullptr, nullptr, instance, nullptr);
    if (hwnd && !SetLayeredWindowAttributes(hwnd, 0, 255, LWA_ALPHA)) {
        DestroyWindow(hwnd);
        hwnd = nullptr;
    }
    return hwnd;
}

bool contains(const RECT& outer, const RECT& inner) noexcept {
    return outer.left <= inner.left && outer.top <= inner.top && outer.right >= inner.right && outer.bottom >= inner.bottom;
}

bool frame_bounds(const Frame& frame, RECT& area) noexcept {
    if (!frame.width || !frame.height || frame.width > 1024 || frame.height > 128) return false;
    const auto right = std::int64_t(frame.x) + frame.width;
    const auto bottom = std::int64_t(frame.y) + frame.height;
    if (right > (std::numeric_limits<LONG>::max)() || bottom > (std::numeric_limits<LONG>::max)()) return false;
    area = {frame.x, frame.y, static_cast<LONG>(right), static_cast<LONG>(bottom)};
    return true;
}

struct Renderer {
    HINSTANCE instance{};
    HWND hwnd{};
    WindowActivity activity{};
    Composition graphics{};
    Output output{};
    HMONITOR monitor{};
    ULONGLONG recheck_at{}, retry_at{};
    Frame last_frame{};
    bool has_frame{};

    void hide() noexcept {
        if (hwnd && IsWindowVisible(hwnd)) ShowWindow(hwnd, SW_HIDE);
    }

    void reset_surface() noexcept {
        hide();
        if (hwnd) {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            DestroyWindow(hwnd);
            hwnd = nullptr;
        }
        graphics = Composition{};
        activity = WindowActivity{};
        has_frame = false;
    }

    bool start_surface(HWND owner, UINT width, UINT height) noexcept {
        reset_surface();
        if (!instance && !GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS |
            GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, reinterpret_cast<LPCWSTR>(&window_proc), &instance)) return false;
        hwnd = create_window(instance);
        if (!hwnd || FAILED(graphics.create(hwnd, output.adapter.Get(), width, height))) return false;
        activity.owner = owner;
        SetLastError(ERROR_SUCCESS);
        if (!SetWindowLongPtrW(hwnd, GWLP_USERDATA, reinterpret_cast<LONG_PTR>(&activity)) && GetLastError() != ERROR_SUCCESS)
            return false;
        return SetTimer(hwnd, watchdog_timer, 100, nullptr) != 0;
    }

    bool show(Frame frame) noexcept {
        const auto owner = reinterpret_cast<HWND>(frame.game_window);
        RECT area{};
        if (!foreground(owner) || !frame_bounds(frame, area)) {
            hide();
            return false;
        }
        frame.red = unit(frame.red);
        frame.blue = unit(frame.blue);
        frame.red_x = unit(frame.red_x);
        frame.blue_x = unit(frame.blue_x);
        frame.opacity = unit(frame.opacity);
        if (frame.opacity == 0.0f || (frame.red <= 0.2f && frame.blue <= 0.2f)) {
            hide();
            return false;
        }

        const POINT center{frame.x + static_cast<LONG>(frame.width / 2), frame.y + static_cast<LONG>(frame.height / 2)};
        const auto current_monitor = MonitorFromPoint(center, MONITOR_DEFAULTTONULL);
        const auto now = GetTickCount64();
        if (monitor != current_monitor || activity.output_changed || now >= recheck_at) {
            const auto next = find_output(current_monitor);
            if (monitor != current_monitor || activity.output_changed || !next.hdr ||
                output.id.HighPart != next.id.HighPart || output.id.LowPart != next.id.LowPart) reset_surface();
            output = next;
            monitor = current_monitor;
            recheck_at = now + output_recheck_ms;
        }
        if (!output.hdr || !contains(output.bounds, area) || now < retry_at) {
            hide();
            return false;
        }
        if ((!hwnd || owner != activity.owner || graphics.width != frame.width || graphics.height != frame.height) &&
            !start_surface(owner, frame.width, frame.height)) {
            reset_surface();
            retry_at = now + output_recheck_ms;
            return false;
        }

        auto presented = graphics.device->GetDeviceRemovedReason();
        if (SUCCEEDED(presented) && (!has_frame || !IsWindowVisible(hwnd) || !same_frame(frame, last_frame))) {
            const auto uploaded = graphics.upload(frame);
            presented = SUCCEEDED(uploaded) ? graphics.present() : uploaded;
        }
        if (presented != S_OK || !foreground(owner)) {
            hide();
            if (FAILED(presented) && presented != DXGI_ERROR_WAS_STILL_DRAWING) {
                reset_surface();
                retry_at = now + output_recheck_ms;
            }
            return false;
        }
        activity.last_presentation = now;
        if (!SetWindowPos(hwnd, HWND_TOPMOST, frame.x, frame.y, static_cast<int>(frame.width),
            static_cast<int>(frame.height), SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW)) {
            reset_surface();
            retry_at = now + output_recheck_ms;
            return false;
        }
        last_frame = frame;
        has_frame = true;
        return true;
    }
};

std::atomic<DWORD> render_thread{};
Renderer* renderer{};

}  // namespace police_hud_hdr

extern "C" int mandy_police_hdr_present(const police_hud_hdr::Frame* frame) noexcept {
    using namespace police_hud_hdr;
    const auto current = GetCurrentThreadId();
    DWORD expected{};
    if (!frame) {
        if (render_thread.load(std::memory_order_acquire) == current && renderer) renderer->hide();
        return 0;
    }
    if (!render_thread.compare_exchange_strong(expected, current, std::memory_order_acq_rel) && expected != current) return 0;
    if (!renderer) renderer = new (std::nothrow) Renderer;
    return renderer && renderer->show(*frame) ? 1 : 0;
}

extern "C" void mandy_police_hdr_hide() noexcept {
    using namespace police_hud_hdr;
    if (render_thread.load(std::memory_order_acquire) == GetCurrentThreadId() && renderer) renderer->hide();
}

extern "C" void mandy_police_hdr_shutdown() noexcept {
    using namespace police_hud_hdr;
    if (render_thread.load(std::memory_order_acquire) != GetCurrentThreadId()) return;
    if (renderer) {
        renderer->reset_surface();
        if (renderer->instance) UnregisterClassW(window_class, renderer->instance);
        delete renderer;
        renderer = nullptr;
    }
    render_thread.store(0, std::memory_order_release);
}
