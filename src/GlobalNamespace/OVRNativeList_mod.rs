use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRNativeList")]
cordl_type! {
    #[il2cpp("", "OVRNativeList", feature = "OVRNativeList")]
    class OVRNativeList: __il::Il2CppObject {
        types {
            #[cfg(feature = "OVRNativeList+CapacityHelper")]
            pub CapacityHelper = crate::GlobalNamespace::OVRNativeList_CapacityHelper;
        }
        methods {
            static fn ToNativeList<T>(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, allocator: crate::Unity::Collections::Allocator) -> crate::GlobalNamespace::OVRNativeList_1<T>;
            static fn WithSuggestedCapacityFrom_ByRefMut1<T>(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, nonAllocatingEnumerable: __il::ByRefMut<crate::GlobalNamespace::OVREnumerable_1<T>>) -> crate::GlobalNamespace::OVRNativeList_CapacityHelper = "WithSuggestedCapacityFrom";
            static fn WithSuggestedCapacityFrom_IEnumerable_1_0<T>(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> crate::GlobalNamespace::OVRNativeList_CapacityHelper = "WithSuggestedCapacityFrom";
        }
    }
}
#[cfg(feature = "cordl_class_OVRNativeList+CapacityHelper")]
cordl_type! {
    #[il2cpp("", "OVRNativeList/CapacityHelper", feature = "OVRNativeList+CapacityHelper")]
    struct OVRNativeList_CapacityHelper {
        fields {
            pub _count: crate::System::Nullable_1<i32>,
        }
        methods {
            inst fn AllocateEmpty<T>(allocator: crate::Unity::Collections::Allocator) -> crate::GlobalNamespace::OVRNativeList_1<T>;
            inst fn _ctor(count: crate::System::Nullable_1<i32>) = ".ctor";
        }
    }
}
