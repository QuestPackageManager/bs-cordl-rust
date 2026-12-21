use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+ShaderInfoStorage_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "ShaderInfoStorage`1", feature = "UnityEngine+UIElements+UIR+ShaderInfoStorage_1")]
    class ShaderInfoStorage_1<T>: crate::UnityEngine::UIElements::UIR::BaseShaderInfoStorage, fields_at = 0x14 {
        fields {
            pub m_InitialSize: i32,
            pub m_MaxSize: i32,
            pub m_Format: crate::UnityEngine::TextureFormat,
            pub m_Convert: __il::Gc<crate::System::Func_2<crate::UnityEngine::Color, T>>,
            pub m_Allocator: __il::Gc<crate::UnityEngine::UIElements::UIRAtlasAllocator>,
            pub m_Texture: __il::Gc<crate::UnityEngine::Texture2D>,
            pub m_Texels: crate::Unity::Collections::NativeArray_1<T>,
        }
        methods {
            virtual(6) fn AllocateRect(width: i32, height: i32, uvs: __il::ByRefMut<crate::UnityEngine::RectInt>) -> bool;
            static fn CpuBlit(src: crate::Unity::Collections::NativeArray_1<T>, srcWidth: i32, srcHeight: i32, dst: crate::Unity::Collections::NativeArray_1<T>, dstWidth: i32, dstHeight: i32);
            inst fn CreateOrExpandTexture();
            virtual(9) fn Dispose(disposing: bool);
            ctor fn New(format: crate::UnityEngine::TextureFormat, convert: __il::Gc<crate::System::Func_2<crate::UnityEngine::Color, T>>, initialSize: i32, maxSize: i32);
            virtual(7) fn SetTexel(x: i32, y: i32, color: crate::UnityEngine::Color);
            virtual(8) fn UpdateTexture();
            inst fn _ctor(format: crate::UnityEngine::TextureFormat, convert: __il::Gc<crate::System::Func_2<crate::UnityEngine::Color, T>>, initialSize: i32, maxSize: i32) = ".ctor";
            virtual(5) fn get_texture() -> __il::Gc<crate::UnityEngine::Texture2D>;
        }
    }
}
