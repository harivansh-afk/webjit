# Inline first-contact exploration

Default: **off; rollout gate not met**.

| Repeat | Inline | Rows / 83 | Judge A | Judge B | Median wall s | Mean planner calls | Attempts / tasks | Accepts / B precision | Input / output tokens | Decisions tokens | Label USD |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | off | 83/83 | 33 | 40 | 33.33 | 6.22 | 0/0 | 0 / — | 8,574,154/136,770 | 3,043,017 | $4.661114 |
| 1 | on | 83/83 | 29 | 42 | 45.91 | 5.84 | 341/66 | 7 / 71.4% | 7,619,456/135,013 | 35,438,633 | $4.761900 |
| 2 | off | 31/83 | 14 | 15 | 26.62 | 6.13 | 0/0 | 0 / — | 3,198,558/46,356 | 565,149 | $1.366987 |
| 2 | on | 30/83 | 14 | 16 | 37.08 | 6.13 | 129/25 | 2 / 50.0% | 3,750,484/48,069 | 10,360,181 | $1.480309 |

Matched-task comparison (unpaired rows remain in the per-arm totals above):

| Repeat | Matched tasks | Off B | On B | Off median s | On median s |
|---|---:|---:|---:|---:|---:|
| 1 | 83/83 | 40 | 42 | 33.33 | 45.91 |
| 2 | 30/83 | 15 | 16 | 23.59 | 37.08 |

Missing or failed judgments count as failures. Partial repeats cannot satisfy the gate. Planner-call means and tokens are lower bounds when the harness times out before receiving CLI JSON. Attempts count mid-run warm calls; initial warm-first attempts remain separate.

| Arm | Site | Crawl pages | Crawl s | Labels USD | Label questions | Cleanup verified / crawls |
|---|---|---:|---:|---:|---:|---:|
| off-1 | boardgamegeek.com | 1 | 1.33 | $0.000000 | 0 | 1/1 |
| off-1 | cmp.parkers.co.uk | 0 | 0.00 | $0.001649 | 91 | 0/0 |
| off-1 | coinmarketcap.com | 5 | 6.98 | $0.065067 | 3084 | 0/1 |
| off-1 | college.mayo.edu | 0 | 0.00 | $0.001877 | 94 | 0/0 |
| off-1 | cookpad.com | 16 | 23.52 | $0.002298 | 122 | 1/1 |
| off-1 | courses.erppub.osu.edu | 0 | 0.00 | $0.001137 | 50 | 0/0 |
| off-1 | craigslist.org | 10 | 12.64 | $0.001271 | 58 | 1/1 |
| off-1 | finance.yahoo.com | 19 | 24.84 | $0.344722 | 18566 | 1/1 |
| off-1 | gtm-server.healthline.com | 0 | 0.00 | $0.000187 | 10 | 0/0 |
| off-1 | gtms.qatarairways.com | 0 | 0.00 | $0.000189 | 10 | 0/0 |
| off-1 | iclr.cc | 20 | 30.41 | $0.004036 | 169 | 1/1 |
| off-1 | jankautz.com | 0 | 0.00 | $0.000237 | 10 | 0/0 |
| off-1 | mega.io | 25 | 38.39 | $0.004897 | 201 | 1/1 |
| off-1 | new.mta.info | 22 | 28.22 | $0.004475 | 201 | 1/1 |
| off-1 | opus.analytics.yahoo.com | 0 | 0.00 | $0.000627 | 33 | 0/0 |
| off-1 | registrar.osu.edu | 0 | 0.00 | $0.014409 | 775 | 0/0 |
| off-1 | research.nvidia.com | 0 | 0.00 | $0.016662 | 820 | 0/0 |
| off-1 | scriptseai6686.fedex.com | 0 | 0.00 | $0.000160 | 8 | 0/0 |
| off-1 | seatgeek.com | 1 | 1.32 | $0.000000 | 0 | 1/1 |
| off-1 | tmx.bestbuy.com | 0 | 0.00 | $0.000360 | 18 | 0/0 |
| off-1 | transactions.dmv.virginia.gov | 0 | 0.00 | $0.000531 | 21 | 0/0 |
| off-1 | umdearborn.edu | 0 | 0.00 | $0.002131 | 44 | 0/0 |
| off-1 | umich.edu | 23 | 28.92 | $0.004683 | 194 | 1/1 |
| off-1 | us.megabus.com | 3 | 3.82 | $0.007230 | 347 | 1/1 |
| off-1 | us.shein.com | 25 | 37.96 | $0.301755 | 16033 | 1/1 |
| off-1 | wanderlog.com | 1 | 1.45 | $0.001920 | 76 | 1/1 |
| off-1 | www.accuweather.com | 8 | 10.76 | $0.194953 | 9588 | 1/1 |
| off-1 | www.adoptapet.com | 5 | 7.53 | $0.021017 | 1060 | 1/1 |
| off-1 | www.allrecipes.com | 25 | 30.74 | $0.048588 | 2182 | 1/1 |
| off-1 | www.apartments.com | 5 | 9.41 | $0.019261 | 942 | 0/1 |
| off-1 | www.apple.com | 25 | 33.42 | $0.646299 | 40709 | 1/1 |
| off-1 | www.bbb.org | 11 | 14.26 | $0.004068 | 194 | 1/1 |
| off-1 | www.bestbuy.com | 13 | 20.07 | $0.108761 | 4791 | 1/1 |
| off-1 | www.coursera.org | 25 | 54.31 | $0.028154 | 1198 | 1/1 |
| off-1 | www.craigslist.org | 0 | 0.00 | $0.012035 | 661 | 0/0 |
| off-1 | www.dmv.virginia.gov | 25 | 33.30 | $0.004689 | 206 | 1/1 |
| off-1 | www.drugs.com | 25 | 31.15 | $0.078008 | 4205 | 1/1 |
| off-1 | www.eventbrite.com | 16 | 48.37 | $0.016562 | 765 | 1/1 |
| off-1 | www.fedex.com | 1 | 1.52 | $0.293020 | 14509 | 1/1 |
| off-1 | www.flightaware.com | 8 | 90.11 | $0.090196 | 4815 | 1/1 |
| off-1 | www.foxsports.com | 10 | 17.39 | $0.393591 | 22884 | 0/1 |
| off-1 | www.google.com | 11 | 16.02 | $0.007315 | 370 | 1/1 |
| off-1 | www.healthgrades.com | 25 | 34.75 | $0.073879 | 3533 | 1/1 |
| off-1 | www.healthline.com | 8 | 10.44 | $0.048077 | 2149 | 1/1 |
| off-1 | www.justice.gov | 9 | 11.14 | $0.002196 | 99 | 1/1 |
| off-1 | www.landwatch.com | 1 | 1.67 | $0.000000 | 0 | 1/1 |
| off-1 | www.macys.com | 25 | 41.96 | $0.896740 | 51718 | 1/1 |
| off-1 | www.marriott.com | 1 | 1.51 | $0.000000 | 0 | 1/1 |
| off-1 | www.mayoclinic.org | 25 | 34.84 | $0.031244 | 1422 | 1/1 |
| off-1 | www.merriam-webster.com | 14 | 19.58 | $0.076401 | 2849 | 1/1 |
| off-1 | www.mta.info | 0 | 0.00 | $0.001563 | 61 | 0/0 |
| off-1 | www.nba.com | 14 | 18.69 | $0.099661 | 4681 | 1/1 |
| off-1 | www.nfl.com | 25 | 31.47 | $0.037714 | 1737 | 1/1 |
| off-1 | www.nvidia.com | 0 | 3.02 | $0.082667 | 4454 | 0/1 |
| off-1 | www.nyse.com | 10 | 13.20 | $0.020593 | 1032 | 1/1 |
| off-1 | www.osu.edu | 21 | 28.87 | $0.021837 | 1071 | 1/1 |
| off-1 | www.parkers.co.uk | 16 | 20.96 | $0.071467 | 4163 | 1/1 |
| off-1 | www.qatarairways.com | 6 | 8.46 | $0.018944 | 856 | 1/1 |
| off-1 | www.recreation.gov | 16 | 20.30 | $0.175723 | 9280 | 1/1 |
| off-1 | www.reddit.com | 1 | 1.34 | $0.003702 | 191 | 1/1 |
| off-1 | www.redfin.com | 8 | 13.21 | $0.019913 | 915 | 1/1 |
| off-1 | www.rottentomatoes.com | 12 | 18.93 | $0.094950 | 4552 | 1/1 |
| off-1 | www.stubhub.com | 15 | 20.77 | $0.018231 | 803 | 1/1 |
| off-1 | www.theweathernetwork.com | 1 | 1.32 | $0.044206 | 2020 | 1/1 |
| off-1 | www.thumbtack.com | 4 | 6.18 | $0.023180 | 1076 | 1/1 |
| off-1 | www.ups.com | 4 | 5.28 | $0.049201 | 2296 | 1/1 |
| on-1 | boardgamegeek.com | 1 | 1.32 | $0.000000 | 0 | 1/1 |
| on-1 | coinmarketcap.com | 5 | 8.01 | $0.061160 | 2976 | 1/1 |
| on-1 | college.mayo.edu | 0 | 0.00 | $0.001823 | 91 | 0/0 |
| on-1 | cookpad.com | 11 | 15.44 | $0.004525 | 217 | 1/1 |
| on-1 | finance.yahoo.com | 12 | 16.58 | $0.272300 | 14417 | 1/1 |
| on-1 | gtm-server.healthline.com | 0 | 0.00 | $0.000187 | 10 | 0/0 |
| on-1 | gtms.qatarairways.com | 0 | 0.00 | $0.000189 | 10 | 0/0 |
| on-1 | iclr.cc | 12 | 19.43 | $0.004115 | 169 | 1/1 |
| on-1 | jankautz.com | 0 | 0.00 | $0.000237 | 10 | 0/0 |
| on-1 | mega.io | 12 | 26.48 | $0.003046 | 120 | 1/1 |
| on-1 | opus.analytics.yahoo.com | 0 | 0.00 | $0.000291 | 16 | 0/0 |
| on-1 | registrar.osu.edu | 0 | 0.00 | $0.015879 | 793 | 0/0 |
| on-1 | research.nvidia.com | 0 | 0.00 | $0.013098 | 820 | 0/0 |
| on-1 | scriptseai6686.fedex.com | 0 | 0.00 | $0.000160 | 8 | 0/0 |
| on-1 | search.justice.gov | 0 | 0.00 | $0.001502 | 53 | 0/0 |
| on-1 | seatgeek.com | 12 | 15.49 | $0.147316 | 7732 | 1/1 |
| on-1 | synctranscend.eventbrite.com | 0 | 0.00 | $0.000167 | 9 | 0/0 |
| on-1 | transactions.dmv.virginia.gov | 0 | 0.00 | $0.001936 | 100 | 0/0 |
| on-1 | umdearborn.edu | 0 | 0.00 | $0.002123 | 44 | 0/0 |
| on-1 | umich.edu | 11 | 14.54 | $0.003088 | 124 | 1/1 |
| on-1 | us.megabus.com | 3 | 3.95 | $0.007548 | 366 | 1/1 |
| on-1 | us.shein.com | 12 | 20.08 | $0.328749 | 17565 | 1/1 |
| on-1 | wanderlog.com | 1 | 1.42 | $0.001832 | 71 | 1/1 |
| on-1 | www.accuweather.com | 4 | 5.72 | $0.176900 | 8930 | 1/1 |
| on-1 | www.adoptapet.com | 5 | 10.11 | $0.022362 | 1114 | 1/1 |
| on-1 | www.allrecipes.com | 12 | 15.36 | $0.045880 | 2103 | 1/1 |
| on-1 | www.apartments.com | 5 | 7.93 | $0.013558 | 684 | 1/1 |
| on-1 | www.apple.com | 12 | 19.76 | $0.646417 | 40780 | 1/1 |
| on-1 | www.bbb.org | 8 | 9.89 | $0.002063 | 90 | 1/1 |
| on-1 | www.bestbuy.com | 9 | 14.87 | $0.078184 | 3801 | 1/1 |
| on-1 | www.coursera.org | 12 | 31.55 | $0.021906 | 1104 | 0/1 |
| on-1 | www.craigslist.org | 8 | 10.25 | $0.012525 | 689 | 1/1 |
| on-1 | www.dmv.virginia.gov | 12 | 15.82 | $0.005643 | 249 | 1/1 |
| on-1 | www.drugs.com | 12 | 15.34 | $0.072568 | 3943 | 1/1 |
| on-1 | www.eventbrite.com | 10 | 16.92 | $0.019132 | 923 | 1/1 |
| on-1 | www.fedex.com | 1 | 1.47 | $0.298761 | 14633 | 1/1 |
| on-1 | www.flightaware.com | 12 | 20.18 | $0.092385 | 5049 | 1/1 |
| on-1 | www.foxsports.com | 4 | 5.92 | $0.391156 | 22965 | 1/1 |
| on-1 | www.google.com | 0 | 0.00 | $0.007323 | 337 | 0/0 |
| on-1 | www.healthgrades.com | 12 | 16.74 | $0.066328 | 3411 | 1/1 |
| on-1 | www.healthline.com | 8 | 10.40 | $0.039560 | 1709 | 1/1 |
| on-1 | www.justice.gov | 9 | 13.36 | $0.003740 | 152 | 1/1 |
| on-1 | www.landwatch.com | 1 | 1.54 | $0.000000 | 0 | 1/1 |
| on-1 | www.macys.com | 1 | 2.00 | $0.904233 | 51810 | 1/1 |
| on-1 | www.marriott.com | 1 | 1.70 | $0.000000 | 0 | 1/1 |
| on-1 | www.mayoclinic.org | 11 | 16.74 | $0.015846 | 722 | 1/1 |
| on-1 | www.merriam-webster.com | 11 | 14.39 | $0.101929 | 3504 | 1/1 |
| on-1 | www.mta.info | 12 | 15.32 | $0.003791 | 157 | 1/1 |
| on-1 | www.nba.com | 12 | 16.04 | $0.082025 | 3939 | 1/1 |
| on-1 | www.nfl.com | 12 | 17.06 | $0.051814 | 2239 | 1/1 |
| on-1 | www.nvidia.com | 12 | 17.57 | $0.083499 | 4597 | 1/1 |
| on-1 | www.nyse.com | 1 | 1.37 | $0.022455 | 1020 | 1/1 |
| on-1 | www.osu.edu | 12 | 18.88 | $0.021814 | 1008 | 0/1 |
| on-1 | www.parkers.co.uk | 12 | 15.65 | $0.067689 | 3964 | 1/1 |
| on-1 | www.qatarairways.com | 4 | 9.39 | $0.021078 | 994 | 1/1 |
| on-1 | www.recreation.gov | 10 | 12.81 | $0.265247 | 15309 | 1/1 |
| on-1 | www.reddit.com | 1 | 1.43 | $0.002826 | 133 | 1/1 |
| on-1 | www.redfin.com | 3 | 5.37 | $0.027242 | 1176 | 0/1 |
| on-1 | www.rottentomatoes.com | 12 | 17.02 | $0.051215 | 2433 | 1/1 |
| on-1 | www.stubhub.com | 12 | 15.69 | $0.013550 | 614 | 1/1 |
| on-1 | www.theweathernetwork.com | 0 | 0.00 | $0.045544 | 2125 | 0/0 |
| on-1 | www.thumbtack.com | 4 | 5.85 | $0.027599 | 1170 | 1/1 |
| on-1 | www.ups.com | 3 | 4.42 | $0.064843 | 2784 | 1/1 |
| off-2 | cookpad.com | 15 | 22.69 | $0.004032 | 176 | 1/1 |
| off-2 | craigslist.org | 10 | 14.60 | $0.001271 | 58 | 1/1 |
| off-2 | gtms.qatarairways.com | 0 | 0.00 | $0.000189 | 10 | 0/0 |
| off-2 | jankautz.com | 0 | 0.00 | $0.000237 | 10 | 0/0 |
| off-2 | new.mta.info | 1 | 1.31 | $0.000000 | 0 | 1/1 |
| off-2 | research.nvidia.com | 0 | 0.00 | $0.013098 | 820 | 0/0 |
| off-2 | transactions.dmv.virginia.gov | 0 | 0.00 | $0.000531 | 21 | 0/0 |
| off-2 | umdearborn.edu | 0 | 0.00 | $0.002131 | 44 | 0/0 |
| off-2 | umich.edu | 23 | 29.57 | $0.004529 | 186 | 1/1 |
| off-2 | us.megabus.com | 3 | 3.92 | $0.007230 | 347 | 1/1 |
| off-2 | us.shein.com | 25 | 37.84 | $0.203335 | 10665 | 1/1 |
| off-2 | www.accuweather.com | 8 | 10.48 | $0.165456 | 8405 | 1/1 |
| off-2 | www.bbb.org | 11 | 14.70 | $0.002586 | 110 | 1/1 |
| off-2 | www.bestbuy.com | 12 | 20.61 | $0.137256 | 6214 | 1/1 |
| off-2 | www.craigslist.org | 0 | 0.00 | $0.009098 | 470 | 0/0 |
| off-2 | www.dmv.virginia.gov | 25 | 32.00 | $0.005173 | 245 | 1/1 |
| off-2 | www.drugs.com | 0 | 10.03 | $0.069412 | 3897 | 0/1 |
| off-2 | www.google.com | 11 | 16.21 | $0.002741 | 131 | 1/1 |
| off-2 | www.healthgrades.com | 25 | 35.18 | $0.067240 | 3465 | 1/1 |
| off-2 | www.justice.gov | 9 | 13.39 | $0.001479 | 67 | 1/1 |
| off-2 | www.marriott.com | 0 | 3.02 | $0.049516 | 1828 | 0/1 |
| off-2 | www.mayoclinic.org | 25 | 43.07 | $0.030813 | 1445 | 1/1 |
| off-2 | www.mta.info | 0 | 0.00 | $0.001563 | 61 | 0/0 |
| off-2 | www.nfl.com | 24 | 16.96 | $0.047290 | 2098 | 1/1 |
| off-2 | www.nvidia.com | 23 | 33.95 | $0.084857 | 4601 | 1/1 |
| off-2 | www.nyse.com | 9 | 11.95 | $0.022483 | 1039 | 1/1 |
| off-2 | www.parkers.co.uk | 22 | 34.49 | $0.057557 | 3384 | 1/1 |
| off-2 | www.qatarairways.com | 6 | 9.80 | $0.120519 | 6898 | 1/1 |
| off-2 | www.recreation.gov | 20 | 30.92 | $0.173983 | 9108 | 1/1 |
| off-2 | www.stubhub.com | 15 | 21.78 | $0.016501 | 720 | 1/1 |
| off-2 | www.theweathernetwork.com | 12 | 15.41 | $0.039756 | 1844 | 1/1 |
| off-2 | www.thumbtack.com | 4 | 6.18 | $0.025127 | 1076 | 1/1 |
| on-2 | cookpad.com | 10 | 14.43 | $0.003012 | 131 | 1/1 |
| on-2 | gtms.qatarairways.com | 0 | 0.00 | $0.000189 | 10 | 0/0 |
| on-2 | jankautz.com | 0 | 0.00 | $0.000237 | 10 | 0/0 |
| on-2 | research.nvidia.com | 0 | 0.00 | $0.016662 | 820 | 0/0 |
| on-2 | transactions.dmv.virginia.gov | 0 | 0.00 | $0.001614 | 82 | 0/0 |
| on-2 | umdearborn.edu | 0 | 0.00 | $0.002131 | 44 | 0/0 |
| on-2 | umich.edu | 12 | 15.84 | $0.003083 | 124 | 1/1 |
| on-2 | us.megabus.com | 3 | 3.96 | $0.007242 | 351 | 1/1 |
| on-2 | us.shein.com | 12 | 26.23 | $0.336623 | 17940 | 0/1 |
| on-2 | www.accuweather.com | 4 | 4.69 | $0.155067 | 7955 | 1/1 |
| on-2 | www.bbb.org | 8 | 9.38 | $0.003061 | 140 | 1/1 |
| on-2 | www.bestbuy.com | 9 | 14.55 | $0.115434 | 5228 | 1/1 |
| on-2 | www.buffalobills.com | 0 | 0.00 | $0.031780 | 1466 | 0/0 |
| on-2 | www.craigslist.org | 8 | 10.96 | $0.009137 | 498 | 1/1 |
| on-2 | www.dmv.virginia.gov | 12 | 16.33 | $0.003380 | 145 | 1/1 |
| on-2 | www.drugs.com | 12 | 15.42 | $0.073016 | 3909 | 1/1 |
| on-2 | www.google.com | 0 | 0.00 | $0.000514 | 28 | 0/0 |
| on-2 | www.healthgrades.com | 12 | 16.86 | $0.069081 | 3439 | 1/1 |
| on-2 | www.justice.gov | 9 | 11.27 | $0.002717 | 123 | 1/1 |
| on-2 | www.mayoclinic.org | 12 | 19.26 | $0.035332 | 1582 | 1/1 |
| on-2 | www.mta.info | 12 | 16.55 | $0.003949 | 164 | 1/1 |
| on-2 | www.nfl.com | 12 | 16.75 | $0.053478 | 2327 | 1/1 |
| on-2 | www.nvidia.com | 12 | 20.70 | $0.084509 | 4610 | 1/1 |
| on-2 | www.nyse.com | 1 | 4.37 | $0.019665 | 1018 | 0/1 |
| on-2 | www.parkers.co.uk | 12 | 16.05 | $0.061436 | 3552 | 1/1 |
| on-2 | www.qatarairways.com | 4 | 6.97 | $0.121172 | 6926 | 1/1 |
| on-2 | www.recreation.gov | 11 | 18.12 | $0.184930 | 10102 | 1/1 |
| on-2 | www.stubhub.com | 12 | 16.80 | $0.018485 | 820 | 1/1 |
| on-2 | www.theweathernetwork.com | 9 | 10.99 | $0.039114 | 1836 | 1/1 |
| on-2 | www.thumbtack.com | 4 | 6.77 | $0.024258 | 1084 | 1/1 |

Inline fire: 9/113 tasks. Judge-B precision of inline accepts: 6/9 (66.7%). Detected cross-target attachment incidents: 0. Inline target cleanup verified: 67/72 completed crawl reports.

The read-only follow-up checked 145 completed crawl roots and their recorded attached targets/direct children: 0 remained. Immediate checks above are not rewritten after this follow-up.

Validation: cargo test passed 273 tests (10 opt-in tests ignored); pytest passed 82. The runtime source matches the tested revisions.

Final browser cleanup: port 19234 closed = True; owned Chrome processes remaining = 0.

Label cost is the compiler estimate for successful batches, not billing; failed calls can make this a lower bound. It includes task and crawl compilation into each arm’s atlas. Crawl seconds include bounded cleanup. Background compilation is outside task wall time. Zero-crawl, zero-label-cost hosts are omitted from the per-site table; the full host map remains in summary.json.

## Protocol

Both arms start from independent empty atlas directories in each repeat. Tasks alternate on/off order; repeat 2 reverses the order. All use the same scratch browser/profile on port 19234, incremental-tree Chromium with Agent.fetch, Sonnet 5.5, observation-aware Opus 5.5 judges A/B, and the existing 12-call harness cap. Browser cookies/cache accumulate across tasks and arms; alternating order reduces but does not eliminate that carryover. Another benchmark runs concurrently on a different browser. These are comparisons only between arms in this experiment.

## Implementation

`BDU_EXPLORE_INLINE=1` starts the cold-host worker after initial navigation/settling, before briefing and planning. It owns a background target, blocks unsafe requests, caps charged loads and document requests at 12, and caps crawling at 40 seconds. Per-page snapshots feed the locked host compiler. Schema-backed GET/HEAD candidates publish before labels finish; pending writes cannot generate. Warm retries use the existing decision, document, navigation and phrasing gates. Parent exit or a task-lifetime stop token cancels crawling independently of labelling.

The task recording and crawl snapshots use the same per-host writer and stable endpoint IDs. `inline_warm_attempted`, `inline_warm_accepted`, and `inline_warm_audits` preserve mid-run attempt evidence. Inline mode suppresses the redundant post-task exploration hook while retaining task compilation.

## Commands

```sh
git push origin explore-during-plan
cargo build --release
cargo test
(cd jit && uv run pytest)
BDU_EXPERIMENT_DEADLINE=1793839500 uv run --no-project python bench/explore_inline_measure.py
uv run --project jit python bench/explore_inline_cleanup_audit.py
uv run --no-project python bench/explore_inline_atlas_audit.py
uv run --no-project python bench/explore_inline_report.py
uv run --no-project python bench/explore_inline_archive.py
```

The measurement manifest retains every exact harness invocation and the measured revision/binary hash. The driver reads the OpenAI key from the authorized local file without printing it. Interrupted development pilots are excluded and retained locally under pilot directories.

## Limits and failures

See `bench/results/explore-inline/summary.json` for task errors, compile failures and crawl summaries. Cross-target attachment is guarded and recorded; task focus is not independently sampled, so zero detected attachment incidents is not proof that every possible shared-browser effect is absent. Standard cargo tests pass with opt-in browser tests ignored; the live experiment supplies browser coverage.

The retained rows, judgments, accepted warm audits, compilation/crawl reports and test logs are in [evidence.tar.gz](../../bench/results/explore-inline/evidence.tar.gz), with exact byte hashes in [evidence-index.json](../../bench/results/explore-inline/evidence-index.json). Atlas ID and pending-method checks are in [atlas-invariants.json](../../bench/results/explore-inline/atlas-invariants.json). The recorded command uses this experiment’s deadline; reruns require a future deadline and fresh atlas/result paths.

## Not completed

Full two-repeat measurement is incomplete: off-2: 31/83 retained tasks; on-2: 30/83 retained tasks. The hard wall budget takes precedence; partial repeats do not establish the rollout gate.

## Runtime failures

- off-1, `2207bb4f21786690cfed20b37253fb8b`:     action failed: navigate https://www.theweathernetwork.com/: net::ERR_TOO_MANY_REDIRECTS
- off-1, `bbbc243b4f18a7a897f0bc84e11d293f`: Error: action failed: CDP Accessibility.getFullAXTree did not answer within 30s
- off-1, `c2153fc053112e89c2f103869c4d6890`: TimeoutError: task exceeded wall-clock limit
- on-1, `2207bb4f21786690cfed20b37253fb8b`:     action failed: navigate https://www.theweathernetwork.com/: net::ERR_TOO_MANY_REDIRECTS
- on-1, `c2153fc053112e89c2f103869c4d6890`: TimeoutError: task exceeded wall-clock limit

## Inline acceptance failures

- on-1, `26810ed9c123a62992e3eed31db3c5ee`: confirmed false accept. The browser never navigated to or displayed the New York City daily forecast page. It stayed on the AccuWeather homepage with 'New York City' typed in the search box. The forecast data came from background fetch() calls, not from showing the page through the site. The requirement to show daily weather for NYC on AccuWeather is therefore not satisfied.
- on-1, `d71be72aa25c3eab8eea47a0e60382e2`: confirmed false accept. The agent never navigated to or read Apple's dedicated Tech Specs page for the MacBook Air. It summarized spec-like claims from the marketing overview page, obtained through a background fetch rather than browser navigation. Core technical specs such as dimensions, per-size weight and display resolution are missing, as the answer itself acknowledges.
- on-2, `2207bb4f21786690cfed20b37253fb8b`: confirmed false accept. The final answer reports 15 km/h SE with gusts to 23 km/h but states it cannot confirm the data is for Calgary. The task requires Calgary's current wind speed, so this hedge withdraws a core requirement. It also contradicts the page read, which labels the conditions 'Calgary, AB', and the passed Calgary URL guard. The task was therefore not delivered as a confirmed answer.
