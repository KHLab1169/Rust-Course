# Two approvals

Extend the type-state version of the blog post so a PendingReviewPost needs two calls to approve before it becomes a Post. Model the half-approved state as its own type.

Specification:
- Post, DraftPost and PendingReviewPost from the lesson are written for you, with Post::new, content, add_text and request_review. Add the struct HalfApprovedPost { content: String }.
- PendingReviewPost::approve(self) -> HalfApprovedPost and HalfApprovedPost::approve(self) -> Post. The text is kept at every step.
- Both PendingReviewPost and HalfApprovedPost have reject(self) -> DraftPost, which goes back to a draft with the text kept.
- Only Post has content, so a post with one approval can't be read: the compiler checks the rule.

Examples:
- A draft with the text "Two reviewers agree", reviewed and approved twice, has content "Two reviewers agree".

Edge cases: a rejected post is a DraftPost again: more text can be added, and it needs review and two approvals once more.

## Hints

- Add a struct HalfApprovedPost { content: String }.
- Each method moves the content into the next type: HalfApprovedPost { content: self.content }.
- reject returns DraftPost { content: self.content } from either state.

## Explanation

The compiler now enforces the two-approval rule, so no test can ever find a post published with one approval. This is a powerful technique for workflows in regulated domains such as medtech, where a skipped step is a serious defect.
