use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Resources+ResourceLocator")]
cordl_type! {
    #[il2cpp("System.Resources", "ResourceLocator", feature = "System+Resources+ResourceLocator")]
    struct ResourceLocator {
        fields {
            pub _value: __il::Gc<__il::Il2CppObject>,
            pub _dataPos: i32,
        }
        methods {
            static fn CanCache(value: crate::System::Resources::ResourceTypeCode) -> bool;
            inst fn _ctor(dataPos: i32, value: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_DataPosition() -> i32;
            inst fn get_Value() -> __il::Gc<__il::Il2CppObject>;
            inst fn set_Value(value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
