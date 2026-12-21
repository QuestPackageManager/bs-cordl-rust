use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafePtrListDebugView_1")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafePtrListDebugView`1", feature = "Unity+Collections+LowLevel+Unsafe+UnsafePtrListDebugView_1")]
    class UnsafePtrListDebugView_1<T>: __il::Il2CppObject {
        fields {
            pub Data: crate::Unity::Collections::LowLevel::Unsafe::UnsafePtrList_1<T>,
        }
        methods {
            ctor fn New(data: crate::Unity::Collections::LowLevel::Unsafe::UnsafePtrList_1<T>);
            inst fn _ctor(data: crate::Unity::Collections::LowLevel::Unsafe::UnsafePtrList_1<T>) = ".ctor";
            inst fn get_Items() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
        }
    }
}
