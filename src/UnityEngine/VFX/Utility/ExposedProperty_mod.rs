use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+ExposedProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "ExposedProperty", feature = "UnityEngine+VFX+Utility+ExposedProperty")]
    class ExposedProperty: __il::Il2CppObject {
        fields {
            pub m_Name: __il::Gc<__il::Il2CppString>,
            pub m_Id: i32,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(name: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            static fn op_Addition(_cordl_self: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>, other: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>) -> __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>;
            static fn op_Explicit(parameter: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>) -> __il::Gc<__il::Il2CppString>;
            static fn op_Implicit_ExposedProperty1(parameter: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>) -> i32 = "op_Implicit";
            static fn op_Implicit_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty> = "op_Implicit";
        }
    }
}
