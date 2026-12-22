---
id: ACT-PUBLISHER
type: actor
title: Source and memory publisher
status: draft
actor-kind: external-system
---

## Purpose

A publishing application maintains externally owned searchable documents or explicitly submits memory entries to YAKER as their durable record.

## Goals

Know which content revision readers can retrieve, correct or withdraw it without stale passages, and prepare bounded work handoffs.

## Responsibilities

Supply authorized content, stable identity, new revision, provenance and expected versions. Track readiness and report failures. For memory, declare structured kind and supporting references, including registered derivation links for copies and summaries.

## Boundaries

Writing does not confer reading, space management, approval or authority over another scope. Preparing a handoff does not authorize sharing private dependencies. The publisher cannot choose an embedding profile on a request or assert trusted author/instance identity through body text.
