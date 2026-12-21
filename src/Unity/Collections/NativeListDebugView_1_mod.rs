use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeListDebugView_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeListDebugView`1", feature = "Unity+Collections+NativeListDebugView_1")]
    class NativeListDebugView_1<T>: __il::Il2CppObject {
        fields {
            pub Data: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            ctor fn New(array: crate::Unity::Collections::NativeList_1<T>);
            inst fn _ctor(array: crate::Unity::Collections::NativeList_1<T>) = ".ctor";
            inst fn get_Items() -> __il::Gc<__il::Il2CppArray<T>>;
        }
    }
}
