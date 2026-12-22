---
id: TERM-SCOPE
type: domain-term
title: Consumer and domain scope
status: draft
defined-in: BC-RETRIEVAL
---

## Definition

The pair of an authenticated consumer identity and one of its knowledge domains. It remains the outer boundary for sources, operations and searches. An explicit memory space refines that boundary with a stable space identifier and its own grants; it never crosses consumers.

## Distinguish From

A domain name alone is not unique. Several credentials can represent the same consumer with different permissions. Agent, instance and session names do not identify a consumer or grant access. A legacy domain grant alone does not grant access to new explicit spaces.

## Usage

Two consumers can both have a domain called `support` and a source called `returns` without sharing content. Within one consumer/domain, two memory spaces can use the same entry key without collision. Legacy API requests retain their existing document namespace and do not implicitly search explicit memory spaces.
