use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+Internal+RectPropertyBag")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "RectPropertyBag", feature = "Unity+Properties+Internal+RectPropertyBag")]
    class RectPropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::Rect> {
        types {
            #[cfg(feature = "Unity+Properties+Internal+RectPropertyBag+HeightProperty")]
            pub HeightProperty = crate::Unity::Properties::Internal::RectPropertyBag_HeightProperty;
            #[cfg(feature = "Unity+Properties+Internal+RectPropertyBag+WidthProperty")]
            pub WidthProperty = crate::Unity::Properties::Internal::RectPropertyBag_WidthProperty;
            #[cfg(feature = "Unity+Properties+Internal+RectPropertyBag+XProperty")]
            pub XProperty = crate::Unity::Properties::Internal::RectPropertyBag_XProperty;
            #[cfg(feature = "Unity+Properties+Internal+RectPropertyBag+YProperty")]
            pub YProperty = crate::Unity::Properties::Internal::RectPropertyBag_YProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+RectPropertyBag+HeightProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "RectPropertyBag/HeightProperty", feature = "Unity+Properties+Internal+RectPropertyBag+HeightProperty")]
    class RectPropertyBag_HeightProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::Rect, f32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::Rect>) -> f32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::Rect>, value: f32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+RectPropertyBag+WidthProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "RectPropertyBag/WidthProperty", feature = "Unity+Properties+Internal+RectPropertyBag+WidthProperty")]
    class RectPropertyBag_WidthProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::Rect, f32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::Rect>) -> f32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::Rect>, value: f32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+RectPropertyBag+XProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "RectPropertyBag/XProperty", feature = "Unity+Properties+Internal+RectPropertyBag+XProperty")]
    class RectPropertyBag_XProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::Rect, f32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::Rect>) -> f32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::Rect>, value: f32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+RectPropertyBag+YProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "RectPropertyBag/YProperty", feature = "Unity+Properties+Internal+RectPropertyBag+YProperty")]
    class RectPropertyBag_YProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::Rect, f32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::Rect>) -> f32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::Rect>, value: f32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
