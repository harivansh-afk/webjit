| Primary classification | R1 empty caps | R2 empty caps | All 12-call rows |
|---|---:|---:|---:|
| Same guard on same page | 1 | 0 | 1 |
| Missing return with no new reads | 0 | 1 | 1 |
| Alternating two pages | 0 | 0 | 0 |
| Bot wall or login | 3 | 3 | 6 |
| Root navigation every call | 0 | 0 | 0 |
| Search never finds entity | 4 | 3 | 7 |
| Repeated executor errors | 5 | 3 | 10 |
| Other (see per-row notes) | 3 | 2 | 6 |
| **Total** | **16** | **12** | **31** |

| Repeat / task ID | Primary cause | Audit |
|---|---|---|
| 1 / `005be9dd91c95669d6ddde9ae667125c` | Repeated executor errors | Qatar: calls 4-5 obscured; 8/10 offscreen baggage control; 9 wrong link role; 11 offscreen heading. Homepage -> Help -> animals page, never allowance. |
| 1 / `246d654fab7c31d9651007e39e75f74f` | Repeated executor errors | Recreation: selected-state syntax, invalid node IDs, missing sort/heading/dialog. Returns on call 12, but both judges fail; not an empty cap. |
| 1 / `26a0e5c21c145dd8448aa92f35bec5ea` | Search never finds entity | Healthgrades: location selection fails; resets to root at 6, stays there through 10, reaches Columbus results at 11-12 but never finishes telehealth filter. |
| 1 / `3dca7cbe7d086619d837ff9f5312cebc` | Repeated executor errors | SHEIN: calls 6-8 and 10-12 obscured category expansion on Automotive; 3 wrong navigation selector; never reaches Car Jack. |
| 1 / `461ab9b0c7b20ac5f912704480979c65` | Other (see per-row notes) | NYSE: progressive exploration through Regulation and search to Rule 605; calls 10-12 read page/table/July links, all omit return. Trace URLs often truncated away. |
| 1 / `5e1b8254c123c80178cc28e0afdb14f0` | Other (see per-row notes) | SeatGeek: Help footer offscreen twice, then error pages at /help and root. Alternates missing tool with guards on an empty error page. No captured bot/login marker establishes a wall. |
| 1 / `662ae0f2d3ac851dbcdd245f908277e3` | Other (see per-row notes) | Wanderlog: destination autosuggest failures, then road-trip navigation. Returns on call 12; judge B passes. Productive late progress, not an empty cap. |
| 1 / `95cad96f2e43f3c0d8efad1331c77c8c` | Repeated executor errors | Rotten Tomatoes: repeated invalid all selectors (1/2/5/7/9), absent TV heading and final regex miss. Main/navigation/footer reads interrupt the selector loop. |
| 1 / `99daaed9a83c266341d28aa40067d376` | Bot wall or login | BoardGameGeek: Just a moment / Performing security verification throughout; missing tool calls alternate with failed Hotness/Browse guards and repeated status reads. |
| 1 / `9bb63ad0e38d5691a618932a8b31c05a` | Bot wall or login | Google Shopping: search redirects to /sorry; same Nest Hello guard repeatedly fails. Root retry returns to same traffic wall; missing tool and document reads alternate. |
| 1 / `9f1cba613830ca1c6a58f9498c06e679` | Search never finds entity | Redfin: variations of St Augustine do not select the destination; repeated URL guards on /real-estate-agents, then obscured suggestions. Last program navigates farther but has no return. |
| 1 / `bb314cb80f0f8489135cbf59074d11e2` | Other (see per-row notes) | ICLR: menu/year exploration misses 2016; resets root at 5/9, wanders to 2026 and Downloads. Different pages, not a strict two-page cycle or root every call. |
| 1 / `bbbc243b4f18a7a897f0bc84e11d293f` | Search never finds entity | NBA: Chris Paul absent from current-season rows; invalid All selection followed by pagination/regex misses. Multiple new table reads, entity never found. |
| 1 / `c2153fc053112e89c2f103869c4d6890` | Same guard on same page | Thumbtack: Every week radio absent at 5/6/11 on instant-results; intervening modal obscuration at 7/8. Root retry at 12 repeats search without resolving weekly requirement. |
| 1 / `cad62d2be0c53f08a416457486b3db23` | Repeated executor errors | Adopt-a-Pet: textbox role mismatch and offscreen Location/Charlottesville, disabled Loading button; keyboard workaround reaches search interstitial at 12 but old textbox guard fails. |
| 1 / `d71be72aa25c3eab8eea47a0e60382e2` | Repeated executor errors | Apple: offscreen global/local navigation and missing Tech Specs link repeat; scroll/read detours never expose requested page. |
| 1 / `db1ffb5e60578597d1c3aa3c389ac7b1` | Bot wall or login | Google Shopping: search -> /sorry traffic wall; root retries at 3/6/8 and category navigation still end at /sorry. Repeated missing tool calls. |
| 1 / `e24662008c3be5d56f986f232fcec447` | Search never finds entity | Google Finance: obsolete search labels; moves into #research; root navigation refused, Home obscured, asks new chat UI for WWE without extracting stock history. |
| 2 / `005be9dd91c95669d6ddde9ae667125c` | Missing return with no new reads | Qatar: missing-return loop; calls 9/10 reread baggage/allowance links and add only empty values after root/animals navigation. Calls 1/2/4/6/11 also fail selectors/actions/guards; final navigation read at 12 again omits return. |
| 2 / `20a460a8fe1971b84411c5b1e6ac4186` | Repeated executor errors | StubHub: Edit/searchbox/textbox/combobox absent; search/location controls obscured and Charlottesville text offscreen. Cannot set Las Vegas. |
| 2 / `271b36efd4346721b5542488ff997042` | Repeated executor errors | Best Buy: three obscured search attempts, menu route, bad checked-state guards. Recovers and returns at 12; both judges pass. Not an empty cap. |
| 2 / `29b7372d5a3884a2ba831af2d117af3c` | Search never finds entity | Google Finance Microsoft: legacy search labels and MSFT URL guard fail; #research reads, denied root reset, obscured Home. Eventually clicks option on call 12 but omits return. |
| 2 / `3dca7cbe7d086619d837ff9f5312cebc` | Repeated executor errors | SHEIN: Automotive expansion controls obscured repeatedly; wrong navigation x3 selector; last Car Jack link still absent. |
| 2 / `461ab9b0c7b20ac5f912704480979c65` | Other (see per-row notes) | NYSE: reaches Rule 605 at 7, repeatedly extracts July 2024 links/table at 8-12; link reads resolve to page URL, row selector absent, excessive indexed link reads fail. New reads exist; cannot certify no-new-values from truncated trace. |
| 2 / `662ae0f2d3ac851dbcdd245f908277e3` | Other (see per-row notes) | Wanderlog: navigation/autosuggest exploration 1-8, then Road trip -> route -> drive at 9-11; headings read at 12 without return. Productive late navigation still exhausts cap. |
| 2 / `99daaed9a83c266341d28aa40067d376` | Bot wall or login | BoardGameGeek: security verification throughout; failed negated verification and Hotness guards, missing tools, repeated main reads. |
| 2 / `9bb63ad0e38d5691a618932a8b31c05a` | Bot wall or login | Google Shopping: Nest Hello searches return /sorry; root retries 3/7/11, same guard, repeated unusual-traffic reads and missing tools. |
| 2 / `bbbc243b4f18a7a897f0bc84e11d293f` | Search never finds entity | NBA: wrong All combobox, missing Chris Paul rows; navigates to players at 9, name search still empty, historic toggle at 12; no return. |
| 2 / `d71be72aa25c3eab8eea47a0e60382e2` | Repeated executor errors | Apple: offscreen Mac/local-nav controls and missing Tech Specs repeat; list/article reads and large scrolls cannot locate destination. |
| 2 / `db1ffb5e60578597d1c3aa3c389ac7b1` | Bot wall or login | Google Shopping: Screen size guard fails at /sorry, root/category alternative also lands at traffic wall; final notice read, no return. |
| 2 / `e24662008c3be5d56f986f232fcec447` | Search never finds entity | Google Finance WWE: obsolete selectors, #research, refused root navigation and obscured Home; new Ask anything chat rather than quote search; no proven stock history. |
