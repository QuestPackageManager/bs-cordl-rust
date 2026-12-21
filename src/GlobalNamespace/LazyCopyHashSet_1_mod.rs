use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LazyCopyHashSet_1")]
cordl_type! {
    #[il2cpp("", "LazyCopyHashSet`1", feature = "LazyCopyHashSet_1")]
    class LazyCopyHashSet_1<T>: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::ILazyCopyHashSet_1<T>,
        }
        fields {
            pub _itemsCopy: __il::Gc<crate::System::Collections::Generic::List_1<T>>,
            pub _items: __il::Gc<crate::System::Collections::Generic::HashSet_1<T>>,
            pub _dirty: bool,
        }
        methods {
            inst fn Add(item: T);
            inst fn Clear();
            ctor fn New_0();
            ctor fn New_i32_1(capacity: i32);
            inst fn Remove(item: T);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(capacity: i32) = ".ctor";
            inst fn get_items() -> __il::Gc<crate::System::Collections::Generic::List_1<T>>;
        }
    }
}
