use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Set_1")]
cordl_type! {
    #[il2cpp("System.Linq", "Set`1", feature = "System+Linq+Set_1")]
    class Set_1<TElement>: __il::Il2CppObject {
        fields {
            pub buckets: __il::Gc<__il::Il2CppArray<i32>>,
            pub slots: __il::Gc<__il::Il2CppArray<crate::System::Linq::Set_1_Slot<TElement>>>,
            pub count: i32,
            pub freeList: i32,
            pub comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TElement>>,
        }
        types {
            #[cfg(feature = "System+Linq+Set_1+Slot")]
            pub Slot = crate::System::Linq::Set_1_Slot<TElement>;
        }
        methods {
            inst fn Add(value: TElement) -> bool;
            inst fn Find(value: TElement, add: bool) -> bool;
            inst fn InternalGetHashCode(value: TElement) -> i32;
            ctor fn New(comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TElement>>);
            inst fn Remove(value: TElement) -> bool;
            inst fn Resize();
            inst fn _ctor(comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TElement>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Linq+Set_1+Slot")]
cordl_type! {
    #[il2cpp("System.Linq", "Set`1/Slot", feature = "System+Linq+Set_1+Slot")]
    struct Set_1_Slot<TElement> {
        fields {
            pub hashCode: i32,
            pub value: TElement,
            pub next: i32,
        }
    }
}
