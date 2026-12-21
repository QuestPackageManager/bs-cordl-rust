use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+EraInfo")]
cordl_type! {
    #[il2cpp("System.Globalization", "EraInfo", feature = "System+Globalization+EraInfo")]
    class EraInfo: __il::Il2CppObject {
        fields {
            pub era: i32,
            pub ticks: i64,
            pub yearOffset: i32,
            pub minEraYear: i32,
            pub maxEraYear: i32,
            pub eraName: __il::Gc<__il::Il2CppString>,
            pub abbrevEraName: __il::Gc<__il::Il2CppString>,
            pub englishEraName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_Il2CppString_Il2CppString_Il2CppString1(era: i32, startYear: i32, startMonth: i32, startDay: i32, yearOffset: i32, minEraYear: i32, maxEraYear: i32, eraName: __il::Gc<__il::Il2CppString>, abbrevEraName: __il::Gc<__il::Il2CppString>, englishEraName: __il::Gc<__il::Il2CppString>);
            ctor fn New_i32_i32_i32_i32_i32_i32_i32_0(era: i32, startYear: i32, startMonth: i32, startDay: i32, yearOffset: i32, minEraYear: i32, maxEraYear: i32);
            inst fn _ctor_Il2CppString_Il2CppString_Il2CppString1(era: i32, startYear: i32, startMonth: i32, startDay: i32, yearOffset: i32, minEraYear: i32, maxEraYear: i32, eraName: __il::Gc<__il::Il2CppString>, abbrevEraName: __il::Gc<__il::Il2CppString>, englishEraName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_i32_i32_i32_i32_i32_i32_i32_0(era: i32, startYear: i32, startMonth: i32, startDay: i32, yearOffset: i32, minEraYear: i32, maxEraYear: i32) = ".ctor";
        }
    }
}
