use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+Internal+Vector3PropertyBag")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "Vector3PropertyBag", feature = "Unity+Properties+Internal+Vector3PropertyBag")]
    class Vector3PropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<crate::UnityEngine::Vector3> {
        types {
            #[cfg(feature = "Unity+Properties+Internal+Vector3PropertyBag+XProperty")]
            pub XProperty = crate::Unity::Properties::Internal::Vector3PropertyBag_XProperty;
            #[cfg(feature = "Unity+Properties+Internal+Vector3PropertyBag+YProperty")]
            pub YProperty = crate::Unity::Properties::Internal::Vector3PropertyBag_YProperty;
            #[cfg(feature = "Unity+Properties+Internal+Vector3PropertyBag+ZProperty")]
            pub ZProperty = crate::Unity::Properties::Internal::Vector3PropertyBag_ZProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+Vector3PropertyBag+XProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "Vector3PropertyBag/XProperty", feature = "Unity+Properties+Internal+Vector3PropertyBag+XProperty")]
    class Vector3PropertyBag_XProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::Vector3, f32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::Vector3>) -> f32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::Vector3>, value: f32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+Vector3PropertyBag+YProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "Vector3PropertyBag/YProperty", feature = "Unity+Properties+Internal+Vector3PropertyBag+YProperty")]
    class Vector3PropertyBag_YProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::Vector3, f32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::Vector3>) -> f32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::Vector3>, value: f32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+Vector3PropertyBag+ZProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "Vector3PropertyBag/ZProperty", feature = "Unity+Properties+Internal+Vector3PropertyBag+ZProperty")]
    class Vector3PropertyBag_ZProperty: crate::Unity::Properties::Property_2<crate::UnityEngine::Vector3, f32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<crate::UnityEngine::Vector3>) -> f32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<crate::UnityEngine::Vector3>, value: f32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
