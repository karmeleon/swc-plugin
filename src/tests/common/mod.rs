use std::rc::Rc;
use swc_core::common::comments::Comments;
use swc_core::ecma::ast::{Module, Script};
use swc_core::ecma::visit::{Fold, FoldWith};

/// Wrapper that sets up COMMENTS context before folding.
///
/// This is necessary for `PluginCommentsProxy` to work in tests.
/// It ensures the `swc_common::comments::COMMENTS` thread-local is set
/// so that comment operations (like `add_leading`) function correctly.
pub struct WithComments<F> {
    pub inner: F,
    pub comments: Rc<swc_core::common::comments::SingleThreadedComments>,
}

impl<F: Fold> Fold for WithComments<F> {
    fn fold_module(&mut self, n: Module) -> Module {
        let comments_box: Box<dyn Comments> = Box::new(self.comments.clone());
        swc_core::common::comments::COMMENTS.set(&comments_box, || n.fold_with(&mut self.inner))
    }

    fn fold_script(&mut self, n: Script) -> Script {
        let comments_box: Box<dyn Comments> = Box::new(self.comments.clone());
        swc_core::common::comments::COMMENTS.set(&comments_box, || n.fold_with(&mut self.inner))
    }
}

#[macro_export]
macro_rules! to {
    ($name:ident, $from:expr, $to:expr) => {
        #[test]
        fn $name() {
            use swc_core::ecma::visit::fold_pass;

            swc_core::ecma::transforms::testing::test_transform(
                swc_core::ecma::parser::Syntax::Typescript(swc_core::ecma::parser::TsSyntax {
                    tsx: true,
                    ..Default::default()
                }),
                Some(true),
                |tester| {
                    (
                        swc_core::ecma::transforms::base::resolver(
                            swc_core::common::Mark::new(),
                            swc_core::common::Mark::new(),
                            true,
                        ),
                        fold_pass($crate::tests::common::WithComments {
                            inner: $crate::LinguiMacroFolder::default(),
                            comments: tester.comments.clone(),
                        }),
                    )
                },
                $from,
                $to,
            );
        }
    };

    (production, $name:ident, $from:expr, $to:expr) => {
        #[test]
        fn $name() {
            use swc_core::ecma::visit::fold_pass;

            swc_core::ecma::transforms::testing::test_transform(
                swc_core::ecma::parser::Syntax::Typescript(swc_core::ecma::parser::TsSyntax {
                    tsx: true,
                    ..Default::default()
                }),
                Some(true),
                |tester| {
                    (
                        swc_core::ecma::transforms::base::resolver(
                            swc_core::common::Mark::new(),
                            swc_core::common::Mark::new(),
                            true,
                        ),
                        fold_pass($crate::tests::common::WithComments {
                            inner: $crate::LinguiMacroFolder::new($crate::LinguiOptions {
                                strip_non_essential_fields: true,
                                ..Default::default()
                            }),
                            comments: tester.comments.clone(),
                        }),
                    )
                },
                $from,
                $to,
            );
        }
    };
}
