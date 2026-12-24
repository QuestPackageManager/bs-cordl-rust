use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+BaseShaderInfoStorage")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "BaseShaderInfoStorage", feature = "UnityEngine+UIElements+UIR+BaseShaderInfoStorage")]
    class BaseShaderInfoStorage: __il::Il2CppObject, contract = BaseShaderInfoStorage_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _disposed_k__BackingField: bool,
        }
        methods {
            abstract(6) fn AllocateRect(width: i32, height: i32, uvs: __il::ByRefMut<crate::UnityEngine::RectInt>) -> bool;
            inst fn Dispose_0() = "Dispose";
            virtual(9) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            ctor fn New();
            abstract(7) fn SetTexel(x: i32, y: i32, color: crate::UnityEngine::Color);
            abstract(8) fn UpdateTexture();
            inst fn _ctor() = ".ctor";
            inst fn get_disposed() -> bool;
            abstract(5) fn get_texture() -> __il::Gc<crate::UnityEngine::Texture2D>;
            inst fn set_disposed(value: bool);
        }
    }
}
