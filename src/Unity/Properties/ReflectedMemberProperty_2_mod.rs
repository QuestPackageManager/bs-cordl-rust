use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+ReflectedMemberProperty_2")]
cordl_type! {
    #[il2cpp("Unity.Properties", "ReflectedMemberProperty`2", feature = "Unity+Properties+ReflectedMemberProperty_2")]
    class ReflectedMemberProperty_2<TContainer, TValue>: crate::Unity::Properties::Property_2<TContainer, TValue> {
        fields {
            pub m_Info: __il::Gc<crate::Unity::Properties::IMemberInfo>,
            pub m_IsStructContainerType: bool,
            pub m_GetStructValueAction: __il::Gc<crate::Unity::Properties::ReflectedMemberProperty_2_GetStructValueAction<TContainer, TValue>>,
            pub m_SetStructValueAction: __il::Gc<crate::Unity::Properties::ReflectedMemberProperty_2_SetStructValueAction<TContainer, TValue>>,
            pub m_GetClassValueAction: __il::Gc<crate::Unity::Properties::ReflectedMemberProperty_2_GetClassValueAction<TContainer, TValue>>,
            pub m_SetClassValueAction: __il::Gc<crate::Unity::Properties::ReflectedMemberProperty_2_SetClassValueAction<TContainer, TValue>>,
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _IsReadOnly_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "Unity+Properties+ReflectedMemberProperty_2+GetClassValueAction")]
            pub GetClassValueAction = crate::Unity::Properties::ReflectedMemberProperty_2_GetClassValueAction<TContainer, TValue>;
            #[cfg(feature = "Unity+Properties+ReflectedMemberProperty_2+GetStructValueAction")]
            pub GetStructValueAction = crate::Unity::Properties::ReflectedMemberProperty_2_GetStructValueAction<TContainer, TValue>;
            #[cfg(feature = "Unity+Properties+ReflectedMemberProperty_2+SetClassValueAction")]
            pub SetClassValueAction = crate::Unity::Properties::ReflectedMemberProperty_2_SetClassValueAction<TContainer, TValue>;
            #[cfg(feature = "Unity+Properties+ReflectedMemberProperty_2+SetStructValueAction")]
            pub SetStructValueAction = crate::Unity::Properties::ReflectedMemberProperty_2_SetStructValueAction<TContainer, TValue>;
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<TContainer>) -> TValue;
            ctor fn New(info: __il::Gc<crate::Unity::Properties::IMemberInfo>, name: __il::Gc<__il::Il2CppString>);
            virtual(15) fn SetValue(container: __il::ByRefMut<TContainer>, value: TValue);
            inst fn _ctor(info: __il::Gc<crate::Unity::Properties::IMemberInfo>, name: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+ReflectedMemberProperty_2+GetClassValueAction")]
cordl_type! {
    #[il2cpp("Unity.Properties", "ReflectedMemberProperty`2/GetClassValueAction", feature = "Unity+Properties+ReflectedMemberProperty_2+GetClassValueAction")]
    class ReflectedMemberProperty_2_GetClassValueAction<TContainer, TValue>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(container: TContainer) -> TValue;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+ReflectedMemberProperty_2+GetStructValueAction")]
cordl_type! {
    #[il2cpp("Unity.Properties", "ReflectedMemberProperty`2/GetStructValueAction", feature = "Unity+Properties+ReflectedMemberProperty_2+GetStructValueAction")]
    class ReflectedMemberProperty_2_GetStructValueAction<TContainer, TValue>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(container: __il::ByRefMut<TContainer>) -> TValue;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+ReflectedMemberProperty_2+SetClassValueAction")]
cordl_type! {
    #[il2cpp("Unity.Properties", "ReflectedMemberProperty`2/SetClassValueAction", feature = "Unity+Properties+ReflectedMemberProperty_2+SetClassValueAction")]
    class ReflectedMemberProperty_2_SetClassValueAction<TContainer, TValue>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(container: TContainer, value: TValue);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Properties+ReflectedMemberProperty_2+SetStructValueAction")]
cordl_type! {
    #[il2cpp("Unity.Properties", "ReflectedMemberProperty`2/SetStructValueAction", feature = "Unity+Properties+ReflectedMemberProperty_2+SetStructValueAction")]
    class ReflectedMemberProperty_2_SetStructValueAction<TContainer, TValue>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(container: __il::ByRefMut<TContainer>, value: TValue);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
