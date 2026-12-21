use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+Internal+SystemVersionPropertyBag")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "SystemVersionPropertyBag", feature = "Unity+Properties+Internal+SystemVersionPropertyBag")]
    class SystemVersionPropertyBag: crate::Unity::Properties::ContainerPropertyBag_1<__il::Gc<crate::System::Version>> {
        types {
            #[cfg(feature = "Unity+Properties+Internal+SystemVersionPropertyBag+BuildProperty")]
            pub BuildProperty = crate::Unity::Properties::Internal::SystemVersionPropertyBag_BuildProperty;
            #[cfg(feature = "Unity+Properties+Internal+SystemVersionPropertyBag+MajorProperty")]
            pub MajorProperty = crate::Unity::Properties::Internal::SystemVersionPropertyBag_MajorProperty;
            #[cfg(feature = "Unity+Properties+Internal+SystemVersionPropertyBag+MinorProperty")]
            pub MinorProperty = crate::Unity::Properties::Internal::SystemVersionPropertyBag_MinorProperty;
            #[cfg(feature = "Unity+Properties+Internal+SystemVersionPropertyBag+RevisionProperty")]
            pub RevisionProperty = crate::Unity::Properties::Internal::SystemVersionPropertyBag_RevisionProperty;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+SystemVersionPropertyBag+BuildProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "SystemVersionPropertyBag/BuildProperty", feature = "Unity+Properties+Internal+SystemVersionPropertyBag+BuildProperty")]
    class SystemVersionPropertyBag_BuildProperty: crate::Unity::Properties::Property_2<__il::Gc<crate::System::Version>, i32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<__il::Gc<crate::System::Version>>) -> i32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<__il::Gc<crate::System::Version>>, value: i32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+SystemVersionPropertyBag+MajorProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "SystemVersionPropertyBag/MajorProperty", feature = "Unity+Properties+Internal+SystemVersionPropertyBag+MajorProperty")]
    class SystemVersionPropertyBag_MajorProperty: crate::Unity::Properties::Property_2<__il::Gc<crate::System::Version>, i32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<__il::Gc<crate::System::Version>>) -> i32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<__il::Gc<crate::System::Version>>, value: i32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+SystemVersionPropertyBag+MinorProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "SystemVersionPropertyBag/MinorProperty", feature = "Unity+Properties+Internal+SystemVersionPropertyBag+MinorProperty")]
    class SystemVersionPropertyBag_MinorProperty: crate::Unity::Properties::Property_2<__il::Gc<crate::System::Version>, i32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<__il::Gc<crate::System::Version>>) -> i32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<__il::Gc<crate::System::Version>>, value: i32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+Internal+SystemVersionPropertyBag+RevisionProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "SystemVersionPropertyBag/RevisionProperty", feature = "Unity+Properties+Internal+SystemVersionPropertyBag+RevisionProperty")]
    class SystemVersionPropertyBag_RevisionProperty: crate::Unity::Properties::Property_2<__il::Gc<crate::System::Version>, i32> {
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<__il::Gc<crate::System::Version>>) -> i32;
            ctor fn New();
            virtual(15) fn SetValue(container: __il::ByRefMut<__il::Gc<crate::System::Version>>, value: i32);
            inst fn _ctor() = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
