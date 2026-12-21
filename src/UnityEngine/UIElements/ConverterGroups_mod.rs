use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ConverterGroups")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ConverterGroups", feature = "UnityEngine+UIElements+ConverterGroups")]
    class ConverterGroups: __il::Il2CppObject {
        methods {
            static fn RegisterBooleanConverters();
            static fn RegisterCharConverters();
            static fn RegisterColorConverters();
            static fn RegisterDoubleConverters();
            static fn RegisterFloatConverters();
            static fn RegisterGlobal<TSource, TDestination>(converter: __il::Gc<crate::Unity::Properties::TypeConverter_2<TSource, TDestination>>);
            static fn RegisterInt16Converters();
            static fn RegisterInt32Converters();
            static fn RegisterInt64Converters();
            static fn RegisterInt8Converters();
            static fn RegisterPrimitivesConverter();
            static fn RegisterUInt16Converters();
            static fn RegisterUInt32Converters();
            static fn RegisterUInt64Converters();
            static fn RegisterUInt8Converters();
            static fn TryConvert<TSource, TDestination>(source: __il::ByRefMut<TSource>, destination: __il::ByRefMut<TDestination>) -> bool;
        }
    }
}
