use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+FixupHolder")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "FixupHolder", feature = "System+Runtime+Serialization+FixupHolder")]
    class FixupHolder: __il::Il2CppObject {
        fields {
            pub m_id: i64,
            pub m_fixupInfo: __il::Gc<__il::Il2CppObject>,
            pub m_fixupType: i32,
        }
        methods {
            ctor fn New(id: i64, fixupInfo: __il::Gc<__il::Il2CppObject>, fixupType: i32);
            inst fn _ctor(id: i64, fixupInfo: __il::Gc<__il::Il2CppObject>, fixupType: i32) = ".ctor";
        }
    }
}
