use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Buffer_1")]
cordl_type! {
    #[il2cpp("System.Linq", "Buffer`1", feature = "System+Linq+Buffer_1")]
    struct Buffer_1<TElement> {
        fields {
            pub items: __il::Gc<__il::Il2CppArray<TElement>>,
            pub count: i32,
        }
        methods {
            inst fn ToArray() -> __il::Gc<__il::Il2CppArray<TElement>>;
            inst fn _ctor(source: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TElement>>) = ".ctor";
        }
    }
}
