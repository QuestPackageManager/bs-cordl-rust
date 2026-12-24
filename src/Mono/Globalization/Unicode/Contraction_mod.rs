use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Globalization+Unicode+Contraction")]
cordl_type! {
    #[il2cpp("Mono.Globalization.Unicode", "Contraction", feature = "Mono+Globalization+Unicode+Contraction")]
    class Contraction: __il::Il2CppObject {
        fields {
            pub Index: i32,
            pub Source: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub Replacement: __il::Gc<__il::Il2CppString>,
            pub SortKey: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            ctor fn New(index: i32, source: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, replacement: __il::Gc<__il::Il2CppString>, sortkey: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(index: i32, source: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, replacement: __il::Gc<__il::Il2CppString>, sortkey: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
