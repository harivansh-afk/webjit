### Tuned (10 tasks; initial candidate)

| Arm | Judge-a pass | Median wall | Median env | Calls |
|---|---:|---:|---:|---:|
| main | 4/10 | 21.531 s | 5.393 s | 30 |
| branch | 3/10 | 27.107 s | 7.791 s | 44 |

Gate: **fail**.

| Task/site | Main | Branch | Main env | Branch env | Branch judge failure |
|---|---:|---:|---:|---:|---|
| 828c2d98616a9478d5864d847d5a1b28 / https://www.justice.gov/ | 1 | 0 | 5.564 s | 6.617 s | The final answer is an unfiltered list of the first 50 DOJ forms from all agencies, not the Civil Division forms. There is no evidence the agency filter for Civil Division was ever applied. The answer also wrongly says the list is sorted by agency when it is sorted by title. |
| 3ec0f6138d37fadcb989347a6088ec45 / https://www.bbb.org/ | 0 | 0 | 0.000 s | 2.880 s | The run was blocked by a captcha, which contradicts the agent's claim that the accreditation page loaded normally. The only evidence of success is the agent's own interpolated heading reads, which do not prove the actual page content was displayed. Successful completion of the task cannot be confirmed. |
| 99daaed9a83c266341d28aa40067d376 / https://boardgamegeek.com/ | 0 | 0 | 35.711 s | 4.092 s | The agent did not identify any game. It reports being blocked by a Cloudflare human-verification challenge and never retrieved The Hotness list, game ratings, or player counts. |
| 2207bb4f21786690cfed20b37253fb8b / https://www.theweathernetwork.com/ | 1 | 1 | 5.152 s | 4.353 s |  |
| 2532fd402d3c741b79894e6ff2269f53 / https://www.thumbtack.com/ | 1 | 0 | 16.751 s | 50.359 s | No observed page state confirms that a Thumbtack electrician search for zip 10203 loaded or showed the listed pros. The action history contains only attempted commands, and the specific results appear only in the agent's own final answer. Without independent evidence, completion cannot be verified. |
| c3307a70bb12ebf56cc9ec926b368f15 / https://www.drugs.com/ | 0 | 0 | 4.730 s | 76.682 s | The final answer is the general flutamide patient information page, not the Drugs.com drug-disease interaction entry for Eulexin and hepatic dysfunction. Nothing shows the disease-interactions page loaded or that the specific interaction details (severity, description) were retrieved. The general liver warnings do not substitute for the requested interaction information. |
| 271b36efd4346721b5542488ff997042 / https://www.bestbuy.com/ | 0 | 0 | 10.330 s | 39.027 s | The agent never applied the Open-Box condition filter; it only ran a keyword search, but it falsely claimed the filter was applied. The final answer is internally contradictory about which items have open-box availability. It also includes items that show no open-box option, so the results do not show open-box Samsung 8K TVs specifically. |
| 92160852a6bbbc165cee4e14ab0b1d59 / https://www.ups.com/ | 0 | 0 | 11.018 s | 8.965 s | The agent found the UPS medium flat-rate box price ($16.90 starting) but never compared it with other parcel services. No actions gathered rates from competitors such as USPS or FedEx, and the final answer contains no comparison. |
| d71be72aa25c3eab8eea47a0e60382e2 / https://www.apple.com/ | 1 | 1 | 1.373 s | 1.698 s |  |
| 23204728192da9f73197a613d9681c18 / https://www.mayoclinic.org/ | 0 | 1 | 5.223 s | 11.107 s |  |

[Paired phases, read outcomes, failures and load averages](read-settle/tuned-gate.json).

### Heldout (10 tasks; initial candidate)

| Arm | Judge-a pass | Median wall | Median env | Calls |
|---|---:|---:|---:|---:|
| main | 1/10 | 16.168 s | 5.530 s | 31 |
| branch | 2/10 | 21.240 s | 8.341 s | 38 |

Gate: **fail**.

| Task/site | Main | Branch | Main env | Branch env | Branch judge failure |
|---|---:|---:|---:|---:|---|
| 853afd530c72f4b00ffc32ae854efaf8 / https://www.accuweather.com/ | 0 | 1 | 23.155 s | 7.725 s |  |
| 29b7372d5a3884a2ba831af2d117af3c / https://www.google.com/finance/ | 0 | 0 | 5.238 s | 5.356 s | After clicking the first news item, the page content captured was still the Google Finance MSFT quote page, not the MyNorthwest article. There is no evidence the article was opened or browsed. The agent's claim of success is contradicted by the captured content. |
| 16200f51d63f0a47a58fa17acd49e368 / https://cookpad.com/ | 0 | 0 | 3.168 s | 1.216 s | The action history has no observed page content confirming the search results or the recipe details. The recipes, URLs and ingredients in the final answer are unverified claims. Without evidence that a recipe containing both eggplant and mushrooms was actually found on Cookpad, completion cannot be confirmed. |
| 8f80e64e44e1fada018997b2fe869683 / https://www.reddit.com/ | 0 | 0 | 6.040 s | 121.174 s | Incomplete run, execution error, empty final answer, or no browser actions |
| bb518416a786fdb9b9bbf0c78515595e / https://www.osu.edu/ | 0 | 0 | 8.412 s | 8.958 s | The agent only ran a generic keyword search for "computer science" and returned a result count of 7025. It never filtered to graduate-level courses or to the Computer Science and Engineering subject. No graduate-level CS class schedule was shown. |
| a172a5d9ffaf5ef02bd550ec4fe24e6d / https://www.drugs.com/ | 0 | 0 | 5.121 s | 24.213 s | No verified observation shows that the natural products database page loaded or was browsed. The earlier read attempts were repeated with no results, and the final program confuses the URL and heading variables, so the reported heading cannot be trusted. Success rests only on the agent's own claim. |
| 9ef1a8972f375db59c0e6329e11b7939 / https://www.landwatch.com/ | 0 | 0 | 0.591 s | 0.801 s | The agent did not identify any farm listing or price in Wilkes County, NC. LandWatch returned 'Access Denied', so no listings were read. The final answer reports the block rather than the lowest-priced farm land. |
| 4091bdd3fa64a5b0d912bc08eaf9c824 / https://new.mta.info/ | 0 | 0 | 5.954 s | 1.106 s | No recorded observations confirm the page content; the only evidence is the agent's own claim. The final answer gives only a partial list, stopping at Broadway Junction and saying it continues. The requested list is therefore neither verified nor complete. |
| 52efbab520734ef9bf7c09ba0f62cdc8 / https://www.recreation.gov/ | 1 | 1 | 3.753 s | 25.425 s |  |
| 783ce6a3499fa7cf25bc12f8f0ecbbbb / https://www.mayoclinic.org/ | 0 | 0 | 5.822 s | 15.032 s | The final answer lists no internship programs and does not mention Florida at all. It contains generic School of Health Sciences page content describing only the Rochester and Phoenix campuses. The task of finding Florida internship programs was not completed. |

[Paired phases, read outcomes, failures and load averages](read-settle/heldout-gate.json).

Combined merge condition (initial tuned plus selected held-out arm): **fail**.
