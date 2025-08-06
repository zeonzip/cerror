#![cfg_attr(feature = "no-std", no_std)]

pub trait ContextualError<E> {
    fn set_location(&mut self, loc: E) -> &mut Self;
    fn with_context(&mut self, context: E) -> &mut Self;

    fn get_context(&self) -> &[E];
    fn get_location(&self) -> &core::option::Option<E>;
}

pub mod context_error {
    use core::{
        error::Error,
        fmt::{self, Debug, Display},
        ops::{Deref, DerefMut, Index},
        writeln,
    };

    #[cfg(feature = "no-std")]
    const HEAPLESS_CONTEXT_SIZE: usize = 16;

    #[cfg(feature = "no-std")]
    use heapless::Vec as ContextVec;

    #[cfg(not(feature = "no-std"))]
    use std::vec::Vec as ContextVec;

    #[cfg(not(feature = "no-std"))]
    use std::backtrace::Backtrace;

    use crate::ContextualError;

    /// Wrapper for errors which doesn't implement ContextualError
    pub struct ContextError<ET, CET>
    where
        ET: Error,
    {
        error: ET,
        // TODO: add heapless Vec for nostd
        #[cfg(feature = "no-std")]
        context: ContextVec<CET, HEAPLESS_CONTEXT_SIZE>,
        #[cfg(not(feature = "no-std"))]
        context: ContextVec<CET>,
        location: core::option::Option<CET>,
        #[cfg(not(feature = "no-std"))]
        backtrace: Backtrace,
    }

    impl<ET, CET> ContextError<ET, CET>
    where
        ET: Error,
    {
        pub fn new(error: ET) -> Self {
            Self {
                error,
                context: Vec::new(),
                location: None,
                #[cfg(not(feature = "no-std"))]
                backtrace: Backtrace::capture(),
            }
        }

        pub fn error(&self) -> &ET {
            &self.error
        }

        pub fn into_inner(self) -> ET {
            self.error
        }

        #[cfg(not(feature = "no-std"))]
        pub fn backtrace(&self) -> &Backtrace {
            &self.backtrace
        }
    }

    impl<ET, CET> Debug for ContextError<ET, CET>
    where
        ET: Error + Debug,
        CET: Debug,
    {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            let mut ds = f.debug_struct("ContextError");

            ds.field("error", &self.error)
                .field("location", &self.location)
                .field("context", &self.context);

            #[cfg(not(feature = "no-std"))]
            {
                ds.field("backtrace", &self.backtrace);
            }

            ds.finish()
        }
    }

    impl<ET, CET> From<ET> for ContextError<ET, CET>
    where
        ET: Error,
    {
        fn from(value: ET) -> Self {
            Self::new(value)
        }
    }

    impl<ET, CET> ContextualError<CET> for ContextError<ET, CET>
    where
        ET: Error,
    {
        fn set_location(&mut self, loc: CET) -> &mut Self {
            self.location = core::option::Option::Some(loc);
            self
        }

        fn with_context(&mut self, context: CET) -> &mut Self {
            self.context.push(context);
            self
        }

        fn get_context(&self) -> &[CET] {
            &self.context
        }

        fn get_location(&self) -> &Option<CET> {
            &self.location
        }
    }

    impl<ET: Display + Error, CET: Debug> fmt::Display for ContextError<ET, CET> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match &self.location {
                Some(loc) => {
                    writeln!(f, "[{:?}] {}:", loc, self.error)?;
                }
                None => {
                    writeln!(f, "{}:", self.error)?;
                }
            }

            for context in &self.context {
                writeln!(f, "  {:?}", context)?;
            }

            Ok(())
        }
    }

    impl<ET: Error, CET: Debug> Error for ContextError<ET, CET> {}

    impl<ET: Error, CET> Deref for ContextError<ET, CET> {
        type Target = ET;

        fn deref(&self) -> &Self::Target {
            &self.error
        }
    }

    impl<ET: Error, CET> DerefMut for ContextError<ET, CET> {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.error
        }
    }

    impl<ET: Error, CET> Index<usize> for ContextError<ET, CET> {
        type Output = CET;

        fn index(&self, index: usize) -> &Self::Output {
            &self.context[index]
        }
    }

    pub trait ContextualResult<OK, ET: Error, CET> {
        fn map_contextual(self) -> Result<OK, ContextError<ET, CET>>;
    }

    impl<OK, ET: Error, CET> ContextualResult<OK, ET, CET> for Result<OK, ET> {
        fn map_contextual(self) -> Result<OK, ContextError<ET, CET>> {
            self.map_err(ContextError::new)
        }
    }

    pub trait ContextualErrorResult<OK, ET: Error, CET> {
        fn with_context(self, context: CET) -> Self;
        fn set_location(self, location: CET) -> Self;
    }

    impl<OK, ET: Error, CET> ContextualErrorResult<OK, ET, CET> for Result<OK, ContextError<ET, CET>> {
        fn with_context(self, context: CET) -> Self {
            let new = self.map_err(|mut err| {
                err.with_context(context);
                err
            });

            new
        }

        fn set_location(self, location: CET) -> Self {
            let new = self.map_err(|mut err| {
                err.set_location(location);
                err
            });

            new
        }
    }

    #[macro_export]
    macro_rules! loc_err {
        ($err:expr) => {
            $crate::ContextError::new($err)
        };
        ($err:expr, $location:expr) => {{
            let mut cerr = $crate::ContextError::new($err);

            cerr.with_location($location);

            cerr
        }};
        ($err:expr, $location:expr, $($context:expr),+) => {{
            let mut cerr = $crate::ContextError::new($err);

            cerr.with_location($location);

            $(cerr.with_context($context);)+

            cerr
        }}
    }

    #[macro_export]
    macro_rules! con_err {
        ($err:expr) => {
            $crate::ContextError::new($err)
        };
        ($err:expr, $($context:expr),+) => {{
            let mut cerr = $crate::ContextError::new($err);

            $(cerr.with_context($context);)+

            cerr
        }}
    }
}
