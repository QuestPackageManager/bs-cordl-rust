use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ConverterGroup")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ConverterGroup", feature = "UnityEngine+UIElements+ConverterGroup")]
    class ConverterGroup: __il::Il2CppObject {
        fields {
            pub _id_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _displayName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _description_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub m_Registry: crate::Unity::Properties::ConversionRegistry,
        }
        methods {
            ctor fn New(id: __il::Gc<__il::Il2CppString>, displayName: __il::Gc<__il::Il2CppString>, description: __il::Gc<__il::Il2CppString>);
            inst fn TryConvert<TSource, TDestination>(source: __il::ByRefMut<TSource>, destination: __il::ByRefMut<TDestination>) -> bool;
            inst fn TrySetValue<TContainer, TValue>(container: __il::ByRefMut<TContainer>, path: __il::ByRef<crate::Unity::Properties::PropertyPath>, value: TValue, returnCode: __il::ByRefMut<crate::Unity::Properties::VisitReturnCode>) -> bool;
            inst fn _ctor(id: __il::Gc<__il::Il2CppString>, displayName: __il::Gc<__il::Il2CppString>, description: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_registerRef() -> crate::Unity::Properties::ConversionRegistry as __il::ByRefMut<crate::Unity::Properties::ConversionRegistry>;
            inst fn get_registry() -> crate::Unity::Properties::ConversionRegistry;
        }
    }
}
