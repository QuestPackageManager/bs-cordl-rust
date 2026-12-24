use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IDictionaryPropertyBagAccept_1")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IDictionaryPropertyBagAccept`1", feature = "Unity+Properties+IDictionaryPropertyBagAccept_1")]
    interface IDictionaryPropertyBagAccept_1<TContainer>, contract = IDictionaryPropertyBagAccept_1_Methods {
        methods {
            virtual(0) fn Accept(visitor: __il::Gc<crate::Unity::Properties::IDictionaryPropertyBagVisitor>, container: __il::ByRefMut<TContainer>);
        }
    }
}
