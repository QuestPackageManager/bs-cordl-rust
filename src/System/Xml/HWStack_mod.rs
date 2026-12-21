use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+HWStack")]
cordl_type! {
    #[il2cpp("System.Xml", "HWStack", feature = "System+Xml+HWStack")]
    class HWStack: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
        }
        fields {
            pub stack: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub growthRate: i32,
            pub used: i32,
            pub _cordl_size: i32,
            pub limit: i32,
        }
        methods {
            inst fn AddToTop(o: __il::Gc<__il::Il2CppObject>);
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            ctor fn New_Il2CppArray_i32_i32_i32_2(stack: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, growthRate: i32, used: i32, _cordl_size: i32);
            ctor fn New_i32_0(GrowthRate: i32);
            ctor fn New_i32_i32_1(GrowthRate: i32, limit: i32);
            inst fn Peek() -> __il::Gc<__il::Il2CppObject>;
            inst fn Pop() -> __il::Gc<__il::Il2CppObject>;
            inst fn Push() -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor_Il2CppArray_i32_i32_i32_2(stack: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, growthRate: i32, used: i32, _cordl_size: i32) = ".ctor";
            inst fn _ctor_i32_0(GrowthRate: i32) = ".ctor";
            inst fn _ctor_i32_i32_1(GrowthRate: i32, limit: i32) = ".ctor";
            inst fn get_Item(index: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Length() -> i32;
            inst fn set_Item(index: i32, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
