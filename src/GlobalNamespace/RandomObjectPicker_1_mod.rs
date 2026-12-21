use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RandomObjectPicker_1")]
cordl_type! {
    #[il2cpp("", "RandomObjectPicker`1", feature = "RandomObjectPicker_1")]
    class RandomObjectPicker_1<T>: __il::Il2CppObject {
        fields {
            pub _objects: __il::Gc<__il::Il2CppArray<T>>,
            pub _lastPickTime: f32,
            pub _minimumPickInterval: f32,
        }
        methods {
            ctor fn New_Il2CppArray1(objects: __il::Gc<__il::Il2CppArray<T>>, minimumPickInterval: f32);
            ctor fn New_T0(obj: T, minimumPickInterval: f32);
            inst fn PickRandomObject() -> T;
            inst fn _ctor_Il2CppArray1(objects: __il::Gc<__il::Il2CppArray<T>>, minimumPickInterval: f32) = ".ctor";
            inst fn _ctor_T0(obj: T, minimumPickInterval: f32) = ".ctor";
        }
    }
}
