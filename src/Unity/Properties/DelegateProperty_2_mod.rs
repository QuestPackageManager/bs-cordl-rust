use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+DelegateProperty_2")]
cordl_type! {
    #[il2cpp("Unity.Properties", "DelegateProperty`2", feature = "Unity+Properties+DelegateProperty_2")]
    class DelegateProperty_2<TContainer, TValue>: crate::Unity::Properties::Property_2<TContainer, TValue> {
        fields {
            pub m_Getter: __il::Gc<crate::Unity::Properties::PropertyGetter_2<TContainer, TValue>>,
            pub m_Setter: __il::Gc<crate::Unity::Properties::PropertySetter_2<TContainer, TValue>>,
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(14) fn GetValue(container: __il::ByRefMut<TContainer>) -> TValue;
            ctor fn New(name: __il::Gc<__il::Il2CppString>, getter: __il::Gc<crate::Unity::Properties::PropertyGetter_2<TContainer, TValue>>, setter: __il::Gc<crate::Unity::Properties::PropertySetter_2<TContainer, TValue>>);
            virtual(15) fn SetValue(container: __il::ByRefMut<TContainer>, value: TValue);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, getter: __il::Gc<crate::Unity::Properties::PropertyGetter_2<TContainer, TValue>>, setter: __il::Gc<crate::Unity::Properties::PropertySetter_2<TContainer, TValue>>) = ".ctor";
            virtual(13) fn get_IsReadOnly() -> bool;
            virtual(12) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
