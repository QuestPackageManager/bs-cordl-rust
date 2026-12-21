use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+NoAllocHelpers")]
cordl_type! {
    #[il2cpp("UnityEngine", "NoAllocHelpers", feature = "UnityEngine+NoAllocHelpers")]
    class NoAllocHelpers: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+NoAllocHelpers+ListPrivateFieldAccess_1")]
            pub ListPrivateFieldAccess_1<T> = crate::UnityEngine::NoAllocHelpers_ListPrivateFieldAccess_1<T>;
        }
        methods {
            static fn CreateReadOnlySpan<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>) -> crate::System::ReadOnlySpan_1<T>;
            static fn EnsureListElemCount<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>, count: i32);
            static fn ExtractArrayFromList<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>) -> __il::Gc<__il::Il2CppArray<T>>;
            static fn PrepareListForNativeFill(list: __il::Gc<__il::Il2CppObject>, elementType: __il::Gc<crate::System::Type>, newSize: i32) -> __il::Gc<crate::System::Array>;
            static fn ResetListContents<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>, span: crate::System::ReadOnlySpan_1<T>);
            static fn ResetListSize<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>, _cordl_size: i32);
            static fn SafeLength_Array0(values: __il::Gc<crate::System::Array>) -> i32 = "SafeLength";
            static fn SafeLength_List_1_1<T>(values: __il::Gc<crate::System::Collections::Generic::List_1<T>>) -> i32 = "SafeLength";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+NoAllocHelpers+ListPrivateFieldAccess_1")]
cordl_type! {
    #[il2cpp("UnityEngine", "NoAllocHelpers/ListPrivateFieldAccess`1", feature = "UnityEngine+NoAllocHelpers+ListPrivateFieldAccess_1")]
    class NoAllocHelpers_ListPrivateFieldAccess_1<T>: __il::Il2CppObject {
        fields {
            pub _items: __il::Gc<__il::Il2CppArray<T>>,
            pub _size: i32,
            pub _version: i32,
        }
    }
}
