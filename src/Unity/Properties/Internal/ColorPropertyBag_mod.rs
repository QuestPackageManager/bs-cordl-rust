use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+Internal+ColorPropertyBag")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "ColorPropertyBag", feature = "Unity+Properties+Internal+ColorPropertyBag")]
    class ColorPropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::Color> {
        types {
            #[cfg(feature = "Unity+Properties+Internal+ColorPropertyBag+AProperty")]
            pub AProperty = crate::Unity::Properties::Internal::ColorPropertyBag_AProperty;
            #[cfg(feature = "Unity+Properties+Internal+ColorPropertyBag+BProperty")]
            pub BProperty = crate::Unity::Properties::Internal::ColorPropertyBag_BProperty;
            #[cfg(feature = "Unity+Properties+Internal+ColorPropertyBag+GProperty")]
            pub GProperty = crate::Unity::Properties::Internal::ColorPropertyBag_GProperty;
            #[cfg(feature = "Unity+Properties+Internal+ColorPropertyBag+RProperty")]
            pub RProperty = crate::Unity::Properties::Internal::ColorPropertyBag_RProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+ColorPropertyBag+AProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "ColorPropertyBag/AProperty", feature = "Unity+Properties+Internal+ColorPropertyBag+AProperty")]
    class ColorPropertyBag_AProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::Color, f32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::Color>) -> f32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::Color>, value: f32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+ColorPropertyBag+BProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "ColorPropertyBag/BProperty", feature = "Unity+Properties+Internal+ColorPropertyBag+BProperty")]
    class ColorPropertyBag_BProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::Color, f32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::Color>) -> f32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::Color>, value: f32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+ColorPropertyBag+GProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "ColorPropertyBag/GProperty", feature = "Unity+Properties+Internal+ColorPropertyBag+GProperty")]
    class ColorPropertyBag_GProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::Color, f32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::Color>) -> f32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::Color>, value: f32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+ColorPropertyBag+RProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "ColorPropertyBag/RProperty", feature = "Unity+Properties+Internal+ColorPropertyBag+RProperty")]
    class ColorPropertyBag_RProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::Color, f32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::Color>) -> f32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::Color>, value: f32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
