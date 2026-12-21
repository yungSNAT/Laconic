#!/usr/bin/env node
// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

import { main } from '../lib/installer.mjs';

process.exitCode = await main(process.argv.slice(2));
