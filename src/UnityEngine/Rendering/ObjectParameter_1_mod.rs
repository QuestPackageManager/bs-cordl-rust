use crate::__cordl::prelude::*;
// The parent, `crate::UnityEngine::Rendering::VolumeParameter_1<T>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ObjectParameter_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ObjectParameter`1", feature = "UnityEngine+Rendering+ObjectParameter_1")]
    class ObjectParameter_1<T>: crate::UnityEngine::Rendering::VolumeParameter_1<T>, parent_fields = 0x11 {
        __cordl_parent_m_Value: T,
    } {
        fields {
            pub _parameters_k__BackingField: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::UnityEngine::Rendering::VolumeParameter>>>,
        }
        methods {
            virtual(7) fn Interp(from: __il::Gc<crate::UnityEngine::Rendering::VolumeParameter>, to: __il::Gc<crate::UnityEngine::Rendering::VolumeParameter>, t: f32);
            ctor fn New(value: T);
            inst fn _ctor(value: T) = ".ctor";
            inst fn _set_value_b__9_2(t: __il::Gc<crate::System::Reflection::FieldInfo>) -> __il::Gc<crate::UnityEngine::Rendering::VolumeParameter> = "<set_value>b__9_2";
            inst fn get_overrideState() -> bool;
            inst fn get_parameters() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::UnityEngine::Rendering::VolumeParameter>>>;
            inst fn get_value() -> T;
            inst fn set_overrideState(value: bool);
            inst fn set_parameters(value: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::UnityEngine::Rendering::VolumeParameter>>>);
            inst fn set_value(value: T);
        }
    }
}
