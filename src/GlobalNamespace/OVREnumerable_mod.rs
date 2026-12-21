use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVREnumerable")]
cordl_type! {
    #[il2cpp("", "OVREnumerable", feature = "OVREnumerable")]
    class OVREnumerable: __il::Il2CppObject {
        methods {
            static fn CopyTo<T>(enumerable: crate::GlobalNamespace::OVREnumerable_1<T>, memory: __il::Gc<__il::Il2CppObject>) -> i32;
        }
    }
}
