use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+Internal+ReflectedPropertyBag_1")]
cordl_type! {
    #[il2cpp("Unity.Properties.Internal", "ReflectedPropertyBag`1", feature = "Unity+Properties+Internal+ReflectedPropertyBag_1")]
    class ReflectedPropertyBag_1<TContainer>: crate::Unity::Properties::ContainerPropertyBag_1<TContainer> {
        methods {
            inst fn AddProperty<TValue>(property: __il::Gc<crate::Unity::Properties::Property_2<TContainer, TValue>>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
