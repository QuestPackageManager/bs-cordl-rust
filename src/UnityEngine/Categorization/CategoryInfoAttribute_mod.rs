use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Categorization+CategoryInfoAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Categorization", "CategoryInfoAttribute", feature = "UnityEngine+Categorization+CategoryInfoAttribute")]
    class CategoryInfoAttribute: crate::System::Attribute {
        fields {
            pub _Order_k__BackingField: i32,
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Order(value: i32);
        }
    }
}
