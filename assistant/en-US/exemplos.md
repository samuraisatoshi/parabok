# Examples

Each block below is one question with more than one attempt. The numbers are measurements. Git receives only the attempt a person approves.

## Open a campaign

```text
parabok init --repo .
parabok campaign create search --metric tests_passed:higher --metric latency_ms:lower
parabok seed --repo . --campaign search --path ./hypothesis --premise "the cache fits on disk" --assumption "the disk is local" --intent "fewer reads" --agent researcher
```

The seed JSON brings the variant, the tree, how many files entered, and which weighed more.

## The next hypothesis

```text
parabok record --repo . --workspace ./hypothesis --parent PARENT_PREFIX --premise "the index is a tree" --assumption "the keys are sorted" --intent "a shorter search" --agent researcher --edge mutate
parabok score --repo . --key first-run --variant VARIANT_PREFIX --metric tests_passed=16 --metric latency_ms=4
```

## See what still competes

```text
parabok context --repo . --campaign search --view summary
parabok frontier --repo . --campaign search
parabok why --repo . PREFIX
parabok recall --repo . --campaign search --query "tree"
parabok compare --repo . PREFIX_A PREFIX_B
```

A `why` of a beaten hypothesis, without `reject`, names who won, the metric, and says the motive was not recorded.

## Multiple measurements of the same hypothesis

```text
parabok score --repo . --key try-1 --variant PREFIX --metric tests_passed=10 --metric latency_ms=10
parabok score --repo . --key try-2 --variant PREFIX --metric tests_passed=1 --metric latency_ms=1
parabok score --repo . --key try-3 --variant PREFIX --metric tests_passed=0 --metric latency_ms=20
```

The first two are incomparable and stay on the frontier. The third is worse on both metrics, leaves the frontier, and remains in `why`. Each measurement has its own key. Repeating one call with the same key and the same numbers records nothing new.

## Close on purpose

```text
parabok reject --repo . --variant PREFIX --reason "cache invalidation breaks under concurrent writes"
parabok spend --repo . --campaign search --tokens 15000 --note "hypothesis session" --agent researcher
```

## Keep junk out of the tree

In the seeded folder, `.parabokignore`:

```text
# report
lab/reports
```

Two clones with the same file leave the same paths out. Deleting the file lets `lab/reports` return on the next scan. Hypotheses already recorded are not rewritten.
