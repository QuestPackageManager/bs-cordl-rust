use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Bindings+NativePropertyAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "NativePropertyAttribute", feature = "UnityEngine+Bindings+NativePropertyAttribute")]
    class NativePropertyAttribute: crate::UnityEngine::Bindings::NativeMethodAttribute, fields_at = 0x1c {
        fields {
            pub _TargetType_k__BackingField: crate::UnityEngine::Bindings::TargetType,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(name: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString__cordl_bool_TargetType2(name: __il::Gc<__il::Il2CppString>, isFree: bool, targetType: crate::UnityEngine::Bindings::TargetType);
            ctor fn New_Il2CppString__cordl_bool_TargetType__cordl_bool3(name: __il::Gc<__il::Il2CppString>, isFree: bool, targetType: crate::UnityEngine::Bindings::TargetType, isThreadSafe: bool);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString__cordl_bool_TargetType2(name: __il::Gc<__il::Il2CppString>, isFree: bool, targetType: crate::UnityEngine::Bindings::TargetType) = ".ctor";
            inst fn _ctor_Il2CppString__cordl_bool_TargetType__cordl_bool3(name: __il::Gc<__il::Il2CppString>, isFree: bool, targetType: crate::UnityEngine::Bindings::TargetType, isThreadSafe: bool) = ".ctor";
            inst fn set_TargetType(value: crate::UnityEngine::Bindings::TargetType);
        }
    }
}
