use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+ConcreteTypeVisitor")]
cordl_type! {
    #[il2cpp("Unity.Properties", "ConcreteTypeVisitor", feature = "Unity+Properties+ConcreteTypeVisitor")]
    class ConcreteTypeVisitor: __il::Il2CppObject, contract = ConcreteTypeVisitor_Methods {
        implements {
            crate::Unity::Properties::IPropertyBagVisitor,
        }
        methods {
            ctor fn New();
            inst fn Unity_Properties_IPropertyBagVisitor_Visit<TContainer>(properties: __il::Gc<crate::Unity::Properties::IPropertyBag_1<TContainer>>, container: __il::ByRefMut<TContainer>) = "Unity.Properties.IPropertyBagVisitor.Visit";
            abstract(5) fn VisitContainer<TContainer>(container: __il::ByRefMut<TContainer>);
            inst fn _ctor() = ".ctor";
        }
    }
}
