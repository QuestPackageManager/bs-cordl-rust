use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+KeyValuePairPropertyBag_2")]
cordl_type! {
    #[il2cpp("Unity.Properties", "KeyValuePairPropertyBag`2", feature = "Unity+Properties+KeyValuePairPropertyBag_2")]
    class KeyValuePairPropertyBag_2<TKey, TValue>: crate::Unity::Properties::PropertyBag_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>> {
        implements {
            crate::Unity::Properties::INamedProperties_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>,
        }
        methods {
            static fn GetPropertiesEnumerable() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Unity::Properties::IProperty_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>>>;
            virtual(12) fn GetProperties_0() -> crate::Unity::Properties::PropertyCollection_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>> = "GetProperties";
            virtual(13) fn GetProperties_ByRefMut1(container: __il::ByRefMut<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>) -> crate::Unity::Properties::PropertyCollection_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>> = "GetProperties";
            ctor fn New();
            inst fn TryGetProperty(container: __il::ByRefMut<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>, name: __il::Gc<__il::Il2CppString>, property: __il::ByRefMut<__il::Gc<crate::Unity::Properties::IProperty_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
