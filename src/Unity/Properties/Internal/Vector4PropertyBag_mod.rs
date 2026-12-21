use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+Internal+Vector4PropertyBag")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "Vector4PropertyBag", feature = "Unity+Properties+Internal+Vector4PropertyBag")]
    class Vector4PropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::Vector4> {
        types {
            #[cfg(feature = "Unity+Properties+Internal+Vector4PropertyBag+WProperty")]
            pub WProperty = crate::Unity::Properties::Internal::Vector4PropertyBag_WProperty;
            #[cfg(feature = "Unity+Properties+Internal+Vector4PropertyBag+XProperty")]
            pub XProperty = crate::Unity::Properties::Internal::Vector4PropertyBag_XProperty;
            #[cfg(feature = "Unity+Properties+Internal+Vector4PropertyBag+YProperty")]
            pub YProperty = crate::Unity::Properties::Internal::Vector4PropertyBag_YProperty;
            #[cfg(feature = "Unity+Properties+Internal+Vector4PropertyBag+ZProperty")]
            pub ZProperty = crate::Unity::Properties::Internal::Vector4PropertyBag_ZProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+Vector4PropertyBag+WProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "Vector4PropertyBag/WProperty", feature = "Unity+Properties+Internal+Vector4PropertyBag+WProperty")]
    class Vector4PropertyBag_WProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::Vector4, f32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::Vector4>) -> f32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::Vector4>, value: f32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+Vector4PropertyBag+XProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "Vector4PropertyBag/XProperty", feature = "Unity+Properties+Internal+Vector4PropertyBag+XProperty")]
    class Vector4PropertyBag_XProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::Vector4, f32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::Vector4>) -> f32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::Vector4>, value: f32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+Vector4PropertyBag+YProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "Vector4PropertyBag/YProperty", feature = "Unity+Properties+Internal+Vector4PropertyBag+YProperty")]
    class Vector4PropertyBag_YProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::Vector4, f32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::Vector4>) -> f32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::Vector4>, value: f32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+Vector4PropertyBag+ZProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "Vector4PropertyBag/ZProperty", feature = "Unity+Properties+Internal+Vector4PropertyBag+ZProperty")]
    class Vector4PropertyBag_ZProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::Vector4, f32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::Vector4>) -> f32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::Vector4>, value: f32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
