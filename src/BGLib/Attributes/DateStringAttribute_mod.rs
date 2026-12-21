use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+Attributes+DateStringAttribute")]
cordl_type! {
    #[il2cpp("BGLib.Attributes", "DateStringAttribute", feature = "BGLib+Attributes+DateStringAttribute")]
    class DateStringAttribute: crate::UnityEngine::PropertyAttribute, fields_at = 0x15 {
        fields {
            pub allowEmpty: bool,
        }
        methods {
            ctor fn New(allowEmpty: bool);
            inst fn _ctor(allowEmpty: bool) = ".ctor";
        }
    }
}
