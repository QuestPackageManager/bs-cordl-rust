use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+RegionInfo")]
cordl_type! {
    #[il2cpp("System.Globalization", "RegionInfo", feature = "System+Globalization+RegionInfo")]
    class RegionInfo: __il::Il2CppObject {
        fields {
            pub regionId: i32,
            pub iso2Name: __il::Gc<__il::Il2CppString>,
            pub iso3Name: __il::Gc<__il::Il2CppString>,
            pub win3Name: __il::Gc<__il::Il2CppString>,
            pub englishName: __il::Gc<__il::Il2CppString>,
            pub nativeName: __il::Gc<__il::Il2CppString>,
            pub currencySymbol: __il::Gc<__il::Il2CppString>,
            pub isoCurrencySymbol: __il::Gc<__il::Il2CppString>,
            pub currencyEnglishName: __il::Gc<__il::Il2CppString>,
            pub currencyNativeName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn ClearCachedData();
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn GetByTerritory(ci: __il::Gc<crate::System::Globalization::CultureInfo>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_CultureInfo2(ci: __il::Gc<crate::System::Globalization::CultureInfo>);
            ctor fn New_Il2CppString1(name: __il::Gc<__il::Il2CppString>);
            ctor fn New_i32_0(culture: i32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_CultureInfo2(ci: __il::Gc<crate::System::Globalization::CultureInfo>) = ".ctor";
            inst fn _ctor_Il2CppString1(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_i32_0(culture: i32) = ".ctor";
            inst fn construct_internal_region_from_name(name: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(4) fn get_CurrencyEnglishName() -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn get_CurrencyNativeName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_CurrencySymbol() -> __il::Gc<__il::Il2CppString>;
            static fn get_CurrentRegion() -> __il::Gc<crate::System::Globalization::RegionInfo>;
            virtual(6) fn get_DisplayName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_EnglishName() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_GeoId() -> i32;
            virtual(10) fn get_ISOCurrencySymbol() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn get_IsMetric() -> bool;
            virtual(13) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(11) fn get_NativeName() -> __il::Gc<__il::Il2CppString>;
            virtual(14) fn get_ThreeLetterISORegionName() -> __il::Gc<__il::Il2CppString>;
            virtual(15) fn get_ThreeLetterWindowsRegionName() -> __il::Gc<__il::Il2CppString>;
            virtual(16) fn get_TwoLetterISORegionName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
