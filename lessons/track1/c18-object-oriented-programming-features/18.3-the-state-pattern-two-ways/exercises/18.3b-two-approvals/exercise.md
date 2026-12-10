# Two approvals

Extend the type-state version so a PendingReviewPost needs two calls to approve before it becomes a Post. Model the half-approved state as its own type.

## Hints

- Add a struct HalfApprovedPost { content: String }.
- PendingReviewPost::approve returns HalfApprovedPost; HalfApprovedPost::approve returns Post.
- Add a reject method on both that returns a DraftPost.

## Explanation

The compiler now enforces the two-approval rule, so no test can ever find a post published with one approval. This is a powerful technique for workflows in regulated domains such as medtech, where a skipped step is a serious defect.

## Checklist

- Extend the type-state version so a PendingReviewPost needs two calls to approve before it becomes a Post
- Model the half-approved state as its own type
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
