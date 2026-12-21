use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+CreateAssetMenuAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine", "CreateAssetMenuAttribute", feature = "UnityEngine+CreateAssetMenuAttribute")]
    class CreateAssetMenuAttribute: crate::System::Attribute {
        fields {
            pub _menuName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _fileName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _order_k__BackingField: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_fileName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_menuName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_order(value: i32);
        }
    }
}
