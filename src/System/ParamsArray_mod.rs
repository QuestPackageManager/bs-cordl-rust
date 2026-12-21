use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ParamsArray")]
cordl_type! {
    #[il2cpp("System", "ParamsArray", feature = "System+ParamsArray")]
    struct ParamsArray {
        fields {
            pub _arg0: __il::Gc<__il::Il2CppObject>,
            pub _arg1: __il::Gc<__il::Il2CppObject>,
            pub _arg2: __il::Gc<__il::Il2CppObject>,
            pub _args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            inst fn GetAtSlow(index: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor_Il2CppArray3(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = ".ctor";
            inst fn _ctor_Il2CppObject0(arg0: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_Il2CppObject_Il2CppObject1(arg0: __il::Gc<__il::Il2CppObject>, arg1: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_Il2CppObject_Il2CppObject_Il2CppObject2(arg0: __il::Gc<__il::Il2CppObject>, arg1: __il::Gc<__il::Il2CppObject>, arg2: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_Item(index: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Length() -> i32;
        }
    }
}
