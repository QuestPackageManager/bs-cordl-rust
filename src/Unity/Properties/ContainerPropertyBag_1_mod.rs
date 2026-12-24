use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+ContainerPropertyBag_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "ContainerPropertyBag`1", feature = "Unity+Properties+ContainerPropertyBag_1")]
    class ContainerPropertyBag_1<TContainer>: crate::Unity::Properties::PropertyBag_1<TContainer>, contract = ContainerPropertyBag_1_Methods {
        implements {
            crate::Unity::Properties::INamedProperties_1<TContainer>,
        }
        fields {
            pub m_PropertiesList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Unity::Properties::IProperty_1<TContainer>>>>,
            pub m_PropertiesHash: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::Unity::Properties::IProperty_1<TContainer>>>>,
        }
        methods {
            inst fn AddProperty<TValue>(property: __il::Gc<crate::Unity::Properties::Property_2<TContainer, TValue>>);
            virtual(12) fn GetProperties_0() -> crate::Unity::Properties::PropertyCollection_1<TContainer> = "GetProperties";
            virtual(13) fn GetProperties_ByRefMut1(container: __il::ByRefMut<TContainer>) -> crate::Unity::Properties::PropertyCollection_1<TContainer> = "GetProperties";
            ctor fn New_0();
            ctor fn New_i32_1(initialCapacity: i32);
            inst fn TryGetProperty(container: __il::ByRefMut<TContainer>, name: __il::Gc<__il::Il2CppString>, property: __il::ByRefMut<__il::Gc<crate::Unity::Properties::IProperty_1<TContainer>>>) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(initialCapacity: i32) = ".ctor";
        }
    }
}
