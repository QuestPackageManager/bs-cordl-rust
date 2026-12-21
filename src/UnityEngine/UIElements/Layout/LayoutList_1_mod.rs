use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutList_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutList`1", feature = "UnityEngine+UIElements+Layout+LayoutList_1")]
    struct LayoutList_1<T> {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Allocator: crate::Unity::Collections::Allocator,
            pub m_Data: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Layout+LayoutList_1+Data")]
            pub Data = crate::UnityEngine::UIElements::Layout::LayoutList_1_Data<T>;
        }
        methods {
            inst fn Dispose();
            inst fn EnsureCapacity(capacity: i32);
            inst fn IncreaseCapacity();
            inst fn Insert(index: i32, value: T);
            inst fn RemoveAt(index: i32);
            static fn ResizeArray(fromPtr: __il::Gc<__il::Il2CppObject>, fromCount: i64, toCount: i64, _cordl_size: i64, align: i32, allocator: crate::Unity::Collections::Allocator) -> __il::Gc<__il::Il2CppObject>;
            inst fn ResizeCapacity(capacity: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_Allocator1(initialCapacity: i32, allocator: crate::Unity::Collections::Allocator) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsCreated() -> bool;
            inst fn get_Item(index: i32) -> __il::ByRefMut<T>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutList_1+Data")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutList`1/Data", feature = "UnityEngine+UIElements+Layout+LayoutList_1+Data")]
    struct LayoutList_1_Data<T> {
        fields {
            pub Capacity: i32,
            pub Count: i32,
            pub Values: __il::Gc<__il::Il2CppObject>,
        }
    }
}
