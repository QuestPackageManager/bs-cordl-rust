use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LIV+SDK+Unity+SDKApplicationOutput")]
cordl_type! {
    #[il2cpp("LIV.SDK.Unity", "SDKApplicationOutput", feature = "LIV+SDK+Unity+SDKApplicationOutput")]
    struct SDKApplicationOutput {
        fields {
            pub supportedFeatures: crate::LIV::SDK::Unity::FEATURES,
            pub engineName: __il::Gc<__il::Il2CppString>,
            pub engineVersion: __il::Gc<__il::Il2CppString>,
            pub applicationName: __il::Gc<__il::Il2CppString>,
            pub applicationVersion: __il::Gc<__il::Il2CppString>,
            pub xrDeviceName: __il::Gc<__il::Il2CppString>,
            pub graphicsAPI: __il::Gc<__il::Il2CppString>,
            pub sdkID: __il::Gc<__il::Il2CppString>,
            pub sdkVersion: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn get_empty() -> crate::LIV::SDK::Unity::SDKApplicationOutput;
        }
    }
}
