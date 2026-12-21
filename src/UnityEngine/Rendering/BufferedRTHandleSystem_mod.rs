use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BufferedRTHandleSystem")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BufferedRTHandleSystem", feature = "UnityEngine+Rendering+BufferedRTHandleSystem")]
    class BufferedRTHandleSystem: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_RTHandles: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::RTHandle>>>>>,
            pub m_RTHandleSystem: __il::Gc<crate::UnityEngine::Rendering::RTHandleSystem>,
            pub m_DisposedValue: bool,
        }
        methods {
            inst fn AllocBuffer_Func_3_i32_0(bufferId: i32, allocator: __il::Gc<crate::System::Func_3<__il::Gc<crate::UnityEngine::Rendering::RTHandleSystem>, i32, __il::Gc<crate::UnityEngine::Rendering::RTHandle>>>, bufferCount: i32) = "AllocBuffer";
            inst fn AllocBuffer_i32_ByRefMut_FilterMode_TextureWrapMode__cordl_bool_i32_f32_Il2CppString1(bufferId: i32, bufferCount: i32, descriptor: __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>, filterMode: crate::UnityEngine::FilterMode, wrapMode: crate::UnityEngine::TextureWrapMode, isShadowMap: bool, anisoLevel: i32, mipMapBias: f32, name: __il::Gc<__il::Il2CppString>) = "AllocBuffer";
            inst fn CalculateRatioAgainstMaxSize(width: i32, height: i32) -> crate::UnityEngine::Vector2;
            inst fn ClearBuffers(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            inst fn Dispose_1() = "Dispose";
            inst fn Dispose__cordl_bool0(disposing: bool) = "Dispose";
            inst fn GetFrameRT(bufferId: i32, frameIndex: i32) -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn GetNumFramesAllocated(bufferId: i32) -> i32;
            ctor fn New();
            inst fn ReleaseAll();
            inst fn ReleaseBuffer(bufferId: i32);
            inst fn ResetReferenceSize(width: i32, height: i32);
            inst fn Swap();
            inst fn SwapAndSetReferenceSize(width: i32, height: i32);
            inst fn _AllocBuffer_g__Alloc_12_0(d: __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>, fMode: crate::UnityEngine::FilterMode, wMode: crate::UnityEngine::TextureWrapMode, isShadow: bool, aniso: i32, mipBias: f32, n: __il::Gc<__il::Il2CppString>, arg7: __il::ByRefMut<__il::ValueTypePadding<16>>) -> __il::Gc<crate::UnityEngine::Rendering::RTHandle> = "<AllocBuffer>g__Alloc|12_0";
            inst fn _ctor() = ".ctor";
            inst fn get_maxHeight() -> i32;
            inst fn get_maxWidth() -> i32;
            inst fn get_rtHandleProperties() -> crate::UnityEngine::Rendering::RTHandleProperties;
        }
    }
}
