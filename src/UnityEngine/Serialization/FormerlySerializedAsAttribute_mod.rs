use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Serialization+FormerlySerializedAsAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Serialization", "FormerlySerializedAsAttribute", feature = "UnityEngine+Serialization+FormerlySerializedAsAttribute")]
    class FormerlySerializedAsAttribute: crate::System::Attribute {
        fields {
            pub m_oldName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(oldName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(oldName: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
