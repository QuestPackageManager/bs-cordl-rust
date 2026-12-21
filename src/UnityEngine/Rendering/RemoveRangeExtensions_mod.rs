use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RemoveRangeExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RemoveRangeExtensions", feature = "UnityEngine+Rendering+RemoveRangeExtensions")]
    class RemoveRangeExtensions: __il::Il2CppObject {
        methods {
            static fn TryRemoveElementsInRange<TValue>(list: __il::Gc<crate::System::Collections::Generic::IList_1<TValue>>, index: i32, count: i32, error: __il::ByRefMut<__il::Gc<crate::System::Exception>>) -> bool;
        }
    }
}
