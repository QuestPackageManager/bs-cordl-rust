use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+GenericParameterAttributes")]
cordl_type! {
    #[il2cpp("System.Reflection", "GenericParameterAttributes")]
    enum GenericParameterAttributes: i32 {
        Contravariant = 2i32,
        Covariant = 1i32,
        DefaultConstructorConstraint = 16i32,
        None = 0i32,
        NotNullableValueTypeConstraint = 8i32,
        ReferenceTypeConstraint = 4i32,
        SpecialConstraintMask = 28i32,
        VarianceMask = 3i32,
    }
}
