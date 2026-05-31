pub(crate) use self_referencing::MessageLine;

#[expect(
    clippy::mixed_attributes_style,
    reason = "all the expect below has to be done module-wide because of the macro"
)]
mod self_referencing {
    #![expect(
        clippy::field_scoped_visibility_modifiers,
        clippy::mem_forget,
        clippy::shadow_reuse,
        clippy::shadow_same,
        reason = "part of self_referencing"
    )]

    use crate::messages::piece::Piece;
    use alloc::borrow::Cow;
    use ouroboros::self_referencing;

    #[self_referencing]
    pub(crate) struct MessageLine<'a> {
        pub(crate) line: Cow<'a, str>,
        #[borrows(line)]
        #[covariant]
        pub(crate) pieces: Vec<Piece<'this>>,
    }

    impl<'a> MessageLine<'a> {
        pub(crate) fn build<F>(line: Cow<'a, str>, pieces_builder: F) -> Self
        where
            F: for<'b> FnOnce(&'b str) -> Vec<Piece<'b>>,
        {
            MessageLineBuilder {
                line,
                pieces_builder: |l| pieces_builder(l),
            }
            .build()
        }
    }
}

#[cfg(any(feature = "yaml", feature = "json"))]
impl ::serde::Serialize for MessageLine<'_> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: ::serde::Serializer,
    {
        serializer.serialize_str(self.borrow_line())
    }
}
