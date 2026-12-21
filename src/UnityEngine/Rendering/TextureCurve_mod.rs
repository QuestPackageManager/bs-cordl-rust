use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+TextureCurve")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "TextureCurve", feature = "UnityEngine+Rendering+TextureCurve")]
    class TextureCurve: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _length_k__BackingField: i32,
            pub m_Loop: bool,
            pub m_ZeroValue: f32,
            pub m_Range: f32,
            pub m_Curve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub m_LoopingCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub m_Texture: __il::Gc<crate::UnityEngine::Texture2D>,
            pub m_IsCurveDirty: bool,
            pub m_IsTextureDirty: bool,
        }
        consts {
            k_Precision: i32 = 128i32;
            k_Step: f32 = 0.0078125f32;
        }
        methods {
            inst fn AddKey(_cordl_time: f32, value: f32) -> i32;
            inst fn Dispose();
            inst fn Evaluate(_cordl_time: f32) -> f32;
            inst fn GetTexture() -> __il::Gc<crate::UnityEngine::Texture2D>;
            static fn GetTextureFormat() -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            inst fn MoveKey(index: i32, key: __il::ByRef<crate::UnityEngine::Keyframe>) -> i32;
            ctor fn New_AnimationCurve0(baseCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, zeroValue: f32, _cordl_loop: bool, bounds: __il::ByRef<crate::UnityEngine::Vector2>);
            ctor fn New_Il2CppArray1(keys: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Keyframe>>, zeroValue: f32, _cordl_loop: bool, bounds: __il::ByRef<crate::UnityEngine::Vector2>);
            inst fn Release();
            inst fn RemoveKey(index: i32);
            inst fn SetDirty();
            inst fn SmoothTangents(index: i32, weight: f32);
            inst fn _ctor_AnimationCurve0(baseCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, zeroValue: f32, _cordl_loop: bool, bounds: __il::ByRef<crate::UnityEngine::Vector2>) = ".ctor";
            inst fn _ctor_Il2CppArray1(keys: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Keyframe>>, zeroValue: f32, _cordl_loop: bool, bounds: __il::ByRef<crate::UnityEngine::Vector2>) = ".ctor";
            inst fn get_Item(index: i32) -> crate::UnityEngine::Keyframe;
            inst fn get_length() -> i32;
            inst fn set_length(value: i32);
        }
    }
}
