use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+EnumInfo")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "EnumInfo", feature = "Newtonsoft+Json+Utilities+EnumInfo")]
    class EnumInfo: __il::Il2CppObject {
        fields {
            pub IsFlags: bool,
            pub Values: __il::Gc<__il::Il2CppArray<u64>>,
            pub Names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub ResolvedNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            ctor fn New(isFlags: bool, values: __il::Gc<__il::Il2CppArray<u64>>, names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, resolvedNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor(isFlags: bool, values: __il::Gc<__il::Il2CppArray<u64>>, names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, resolvedNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
        }
    }
}
