use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+SerializedType")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "SerializedType", feature = "UnityEngine+ResourceManagement+Util+SerializedType")]
    struct SerializedType {
        fields {
            pub m_AssemblyName: __il::Gc<__il::Il2CppString>,
            pub m_ClassName: __il::Gc<__il::Il2CppString>,
            pub m_CachedType: __il::Gc<crate::System::Type>,
            pub _ValueChanged_k__BackingField: bool,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_AssemblyName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ClassName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Value() -> __il::Gc<crate::System::Type>;
            inst fn get_ValueChanged() -> bool;
            inst fn set_Value(value: __il::Gc<crate::System::Type>);
            inst fn set_ValueChanged(value: bool);
        }
    }
}
