---
id: TERM-EMBEDDING-PROFILE
type: domain-term
title: Embedding profile
status: draft
defined-in: BC-RETRIEVAL
---

## Definition

An immutable identity for a compatible pair of document and query encodings. It binds the model identifier, its revision or an operator-defined version, input conventions and output dimensions.

## Distinguish From

A routing alias, endpoint address or vector length alone cannot identify the meaning of the coordinates.

## Usage

If a model changes behind an unchanged alias, the operator must assign a new profile before using it. The index must record both the profile and the expected vector length.
