---
id: ACT-READER
type: actor
title: Search consumer
status: draft
actor-kind: external-system
---

## Purpose

An application finds evidence for someone who needs to check a fact or follow a procedure.

## Goals

Find a useful passage by its terminology or meaning and let the person verify the exact source.

## Responsibilities

Request one permitted domain, preserve references when presenting results and distinguish an empty search from a failed search.

## Boundaries

The application controls presentation, prompts and end-user access. It cannot widen its grant, publish with read access or assume a match is an answer.
