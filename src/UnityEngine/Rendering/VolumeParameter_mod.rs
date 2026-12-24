use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+VolumeParameter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "VolumeParameter", feature = "UnityEngine+Rendering+VolumeParameter")]
    class VolumeParameter: __il::Il2CppObject, contract = VolumeParameter_Methods {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub m_OverrideState: bool,
        }
        consts {
            k_DebuggerDisplay: &'static str = "{m_Value} ({m_OverrideState})";
        }
        methods {
            abstract(12) fn Clone() -> __il::Gc<__il::Il2CppObject>;
            inst fn GetValue<T>() -> T;
            abstract(7) fn Interp(from: __il::Gc<crate::UnityEngine::Rendering::VolumeParameter>, to: __il::Gc<crate::UnityEngine::Rendering::VolumeParameter>, t: f32);
            static fn IsObjectParameter(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            ctor fn New();
            virtual(10) fn OnDisable();
            virtual(9) fn OnEnable();
            virtual(11) fn Release();
            abstract(8) fn SetValue(parameter: __il::Gc<crate::UnityEngine::Rendering::VolumeParameter>);
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_overrideState() -> bool;
            virtual(6) fn set_overrideState(value: bool);
        }
    }
}
