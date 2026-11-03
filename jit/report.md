# Compiler collection and replay report

This is compiler validation on one recording per site, not the repeated UI/jit-warm experiment in docs/JIT.md. Answerable means a hand review found the complete Easy-task answer in replayed search or recorded result-detail rows. Successful Input dispatch or replay alone does not establish task completion.

| Site | Requests | Endpoints | Labelled data | SDK functions | Task answerable |
|---|---:|---:|---:|---:|---|
| www.qatarairways.com | 254 | 185 | 3 | 1 | no |
| cookpad.com | 183 | 45 | 7 | 6 | yes |
| umich.edu | 148 | 86 | 5 | 2 | no |
| www.google.com | 283 | 56 | 3 | 1 | no |
| www.stubhub.com | 537 | 90 | 6 | 3 | no |
| www.theweathernetwork.com | 525 | 230 | 21 | 2 | no |
| www.mayoclinic.org | 273 | 55 | 5 | 1 | no |
| www.recreation.gov | 261 | 77 | 11 | 5 | no |
| www.thumbtack.com | 130 | 71 | 2 | 1 | no |
| www.accuweather.com | 290 | 155 | 2 | 2 | yes |
| www.healthgrades.com | 543 | 155 | 9 | 1 | no |
| www.bestbuy.com | 1470 | 268 | 16 | 8 | no |

All-call Decisions input tokens: 18,147,493. Estimated total: **$1.317939** (including superseded audited batches; failed requests without usage cannot be priced). Standard rates: $0.10/M uncached, $0.01/M read, $0.125/M cache write; output free; 2x above 272k input tokens. No regional premium assumed. This is an estimate, not an invoice.

## Decisions latency per batch

| Site | Audit file | HTTP | Seconds | Input tokens | Estimated USD |
|---|---|---:|---:|---:|---:|
| cookpad.com | batch-0000-1793727869052687852-6dd88d7dba3bcce5.json | 200 | 1.667 | 69786 | $0.007960 |
| cookpad.com | batch-0000-1793728153144627826-afda832f31d10d09.json | 200 | 1.187 | 69786 | $0.007960 |
| cookpad.com | batch-0000.json | 200 | 1.105 | 46786 | $0.005101 |
| cookpad.com | batch-0001-1793727870265245911-8560c506d2071f7e.json | 200 | 1.199 | 27510 | $0.002916 |
| cookpad.com | batch-0001-1793728153973001987-8560c506d2071f7e.json | 200 | 0.822 | 27510 | $0.002157 |
| cookpad.com | batch-0001.json | 200 | 0.483 | 17346 | $0.001860 |
| umich.edu | batch-0000-1793727875301611019-dbb84f34cc5317d1.json | 200 | 0.948 | 42292 | $0.004516 |
| umich.edu | batch-0001-1793727875997553564-9b19394749dce6b7.json | 200 | 0.644 | 48181 | $0.005285 |
| umich.edu | batch-0002-1793727877155490745-f2546073c36dfb7e.json | 200 | 1.150 | 47784 | $0.005229 |
| umich.edu | batch-0003-1793727878353206742-62c02fb30d03e792.json | 200 | 1.189 | 36113 | $0.003786 |
| www.accuweather.com | batch-0000-1793728095264987988-1a41086e1a1e95e8.json | 200 | 0.881 | 43114 | $0.004632 |
| www.accuweather.com | batch-0001-1793728096650299347-cb2215f3e4546acb.json | 200 | 1.375 | 168317 | $0.020271 |
| www.accuweather.com | batch-0002-1793728098525386764-5735f05e063cf062.json | 200 | 1.547 | 153202 | $0.018331 |
| www.accuweather.com | batch-0003-1793728101327150785-75b47fdd8264a429.json | 200 | 2.391 | 153099 | $0.004472 |
| www.accuweather.com | batch-0004-1793728103498708542-506d64f56e1e7916.json | 200 | 1.733 | 152892 | $0.004452 |
| www.accuweather.com | batch-0005-1793728105298869788-0d5fb2e09874bfb8.json | 200 | 1.390 | 154739 | $0.004636 |
| www.accuweather.com | batch-0006-1793728106801652252-4244c6165b133d2b.json | 200 | 1.092 | 153755 | $0.004538 |
| www.accuweather.com | batch-0007-1793728108007246113-783a520dbce61c57.json | 200 | 0.794 | 153123 | $0.004475 |
| www.accuweather.com | batch-0008-1793728109467023786-8840e2fafe721d43.json | 200 | 0.972 | 153127 | $0.004475 |
| www.accuweather.com | batch-0009-1793728111322873540-bee8cd375db48319.json | 200 | 1.425 | 154908 | $0.004653 |
| www.accuweather.com | batch-0010-1793728113969641835-4f007c0be3a242f8.json | 200 | 2.236 | 156254 | $0.004788 |
| www.accuweather.com | batch-0011-1793728115975575290-e775cf630d0579e0.json | 200 | 1.597 | 156126 | $0.004775 |
| www.accuweather.com | batch-0012-1793728117594228453-281e2fbbcbcfe88d.json | 200 | 1.206 | 156212 | $0.004784 |
| www.accuweather.com | batch-0013-1793728119001918658-de1f6dc20fb7837c.json | 200 | 0.994 | 157322 | $0.004895 |
| www.accuweather.com | batch-0014-1793728120729409253-0b3ac7db06d5973a.json | 200 | 1.311 | 156632 | $0.004826 |
| www.accuweather.com | batch-0015-1793728122171475398-22f4ba90b6a0dfc2.json | 200 | 1.025 | 156300 | $0.004792 |
| www.accuweather.com | batch-0016-1793728124081832786-a55d4f659cf6d9bd.json | 200 | 1.495 | 157095 | $0.004872 |
| www.accuweather.com | batch-0017-1793728125780662956-1ffe162075849903.json | 200 | 1.283 | 157819 | $0.004944 |
| www.accuweather.com | batch-0018-1793728127300798042-c0e43b2345f7ca91.json | 200 | 1.101 | 157640 | $0.004926 |
| www.accuweather.com | batch-0019-1793728129373329683-1184722be89065cc.json | 200 | 1.652 | 157078 | $0.004870 |
| www.accuweather.com | batch-0020-1793728131125662851-3513f0d266380592.json | 200 | 1.331 | 157713 | $0.004934 |
| www.accuweather.com | batch-0021-1793728133122670642-9aadf45242bfcced.json | 200 | 1.584 | 159001 | $0.005062 |
| www.accuweather.com | batch-0022-1793728135172354118-8437ce238e63935a.json | 200 | 1.635 | 159164 | $0.005079 |
| www.accuweather.com | batch-0023-1793728136652190432-c789dd002a084abd.json | 200 | 1.068 | 158692 | $0.005032 |
| www.accuweather.com | batch-0024-1793728138178634043-69027dc1d997f87a.json | 200 | 1.112 | 159610 | $0.005123 |
| www.accuweather.com | batch-0025-1793728139584930148-998eef3dc3c1a7f4.json | 200 | 0.991 | 154218 | $0.004584 |
| www.accuweather.com | batch-0026-1793728141536332317-d8da3ee987904c09.json | 200 | 1.539 | 152102 | $0.004373 |
| www.accuweather.com | batch-0027-1793728143203861821-cf4b49cc29db70d4.json | 200 | 1.253 | 152053 | $0.004368 |
| www.accuweather.com | batch-0028-1793728144349138923-29a45b4ada63ea21.json | 200 | 0.734 | 153759 | $0.004538 |
| www.accuweather.com | batch-0029-1793728145797572595-6e18a51c5eebaa40.json | 200 | 1.034 | 152011 | $0.004363 |
| www.accuweather.com | batch-0030-1793728147271089599-1f3452717104dc1c.json | 200 | 1.060 | 152610 | $0.004423 |
| www.accuweather.com | batch-0031-1793728149484091418-95e1ca347bf0b223.json | 200 | 1.795 | 153707 | $0.004533 |
| www.accuweather.com | batch-0032-1793728151304772534-d6590cfed93100bc.json | 200 | 1.410 | 154451 | $0.004607 |
| www.accuweather.com | batch-0033-1793728152613335604-b2a1eb750595f6b1.json | 200 | 0.897 | 154201 | $0.004582 |
| www.accuweather.com | batch-0034-1793728154274133892-756e6ba55d07b663.json | 200 | 1.247 | 152748 | $0.004437 |
| www.accuweather.com | batch-0035-1793728155905354684-055b8411d95d6c42.json | 200 | 1.211 | 157063 | $0.018868 |
| www.accuweather.com | batch-0036-1793728157209639817-b882b043502ba5af.json | 200 | 1.163 | 47360 | $0.005148 |
| www.accuweather.com | batch-0037-1793728157755371688-df32c96cdf83ddfc.json | 200 | 0.537 | 39692 | $0.004236 |
| www.accuweather.com | batch-0038-1793728158526651297-2d6b167844993d63.json | 200 | 0.763 | 42477 | $0.004574 |
| www.accuweather.com | batch-0039-1793728159302020521-83ed3b0b999b7c61.json | 200 | 0.764 | 50083 | $0.005533 |
| www.accuweather.com | batch-0040-1793728160504182851-0203342a8fce9c30.json | 200 | 1.184 | 66597 | $0.007585 |
| www.accuweather.com | batch-0041-1793728161389345429-f596baf35bb8660b.json | 200 | 0.877 | 45506 | $0.004944 |
| www.accuweather.com | batch-0042-1793728162397080238-ab6ddf471ac3acdd.json | 200 | 0.999 | 45245 | $0.004931 |
| www.accuweather.com | batch-0043-1793728163291219631-edcc171547125430.json | 200 | 0.843 | 13172 | $0.001470 |
| www.bestbuy.com | batch-0000-1793728164525834838-ab1e39e483848cee.json | 200 | 0.797 | 41838 | $0.004411 |
| www.bestbuy.com | batch-0000-1793728252979225719-6008fe245bfc5fb2.json | 200 | 1.164 | 36569 | $0.003804 |
| www.bestbuy.com | batch-0001-1793728165591447894-6c3bf779e89f82b5.json | 200 | 1.047 | 36821 | $0.003834 |
| www.bestbuy.com | batch-0001-1793728253770697911-24d094f107f8d85b.json | 200 | 0.782 | 43599 | $0.004719 |
| www.bestbuy.com | batch-0002-1793728166568038066-2968feb228536d67.json | 200 | 0.956 | 38947 | $0.004121 |
| www.bestbuy.com | batch-0002-1793728254744734197-e3b4ca6f7c43ca4a.json | 200 | 0.965 | 44847 | $0.004781 |
| www.bestbuy.com | batch-0003-1793728167753403582-7780420874135851.json | 200 | 1.168 | 42483 | $0.004568 |
| www.bestbuy.com | batch-0003-1793728255653853814-6aea78c5c7fafed2.json | 200 | 0.899 | 40010 | $0.004177 |
| www.bestbuy.com | batch-0004-1793728168501574644-77be69cc8dee8006.json | 200 | 0.741 | 41324 | $0.004438 |
| www.bestbuy.com | batch-0004-1793728256126092626-150c1cf00adc036b.json | 200 | 0.458 | 37071 | $0.003900 |
| www.bestbuy.com | batch-0005-1793728169535833414-28dfd2abf921e47a.json | 200 | 1.020 | 48599 | $0.005304 |
| www.bestbuy.com | batch-0005-1793728256713905737-9a35c75142fd3466.json | 200 | 0.580 | 41718 | $0.004444 |
| www.bestbuy.com | batch-0006-1793728170345183567-d9db1f894d422a39.json | 200 | 0.792 | 49757 | $0.005433 |
| www.bestbuy.com | batch-0006-1793728257274614660-9fda144ed4104a53.json | 200 | 0.551 | 42331 | $0.004552 |
| www.bestbuy.com | batch-0007-1793728171126888712-e9cfd5fa6db782a6.json | 200 | 0.762 | 44208 | $0.004780 |
| www.bestbuy.com | batch-0007-1793728258821550644-a4c5eaf71c76ec10.json | 200 | 1.532 | 47913 | $0.005182 |
| www.bestbuy.com | batch-0008-1793728171876901155-5835a2602bbf416c.json | 200 | 0.742 | 50959 | $0.005584 |
| www.bestbuy.com | batch-0008-1793728259665591269-c2728818e7abe0ec.json | 200 | 0.776 | 43081 | $0.004517 |
| www.bestbuy.com | batch-0009-1793728172590368305-eec723a9e33a01c7.json | 200 | 0.698 | 42733 | $0.004486 |
| www.bestbuy.com | batch-0009-1793728260768709610-850c30a365021497.json | 200 | 1.038 | 44149 | $0.004697 |
| www.bestbuy.com | batch-0010-1793728173430644243-97884430cad22642.json | 200 | 0.818 | 47695 | $0.005128 |
| www.bestbuy.com | batch-0010-1793728261417809153-14ecb67317fd4a3a.json | 200 | 0.613 | 52236 | $0.005734 |
| www.bestbuy.com | batch-0011-1793728174334113455-d56b01bbca72695a.json | 200 | 0.871 | 49661 | $0.005407 |
| www.bestbuy.com | batch-0011-1793728262297316218-a167b981e3fd089d.json | 200 | 0.867 | 38923 | $0.004132 |
| www.bestbuy.com | batch-0012-1793728175131635005-6fa1f1dfe101c74b.json | 200 | 0.742 | 44210 | $0.004708 |
| www.bestbuy.com | batch-0012-1793728263437219036-45b881d9b7b85f1e.json | 200 | 1.133 | 47833 | $0.005209 |
| www.bestbuy.com | batch-0013-1793728176195094096-650e778277eddb79.json | 200 | 0.995 | 44329 | $0.003401 |
| www.bestbuy.com | batch-0013-1793728264460120957-e5c9ebe214efd0b5.json | 200 | 1.015 | 45624 | $0.004911 |
| www.bestbuy.com | batch-0014-1793728176445715233-3ead2d5b21758200.json | 200 | 0.211 | 14280 | $0.001742 |
| www.bestbuy.com | batch-0014-1793728265332899246-752cb26920d1a7fa.json | 200 | 0.862 | 41471 | $0.004363 |
| www.bestbuy.com | batch-0015-1793728266509008298-c61e68db019e43b8.json | 200 | 1.158 | 48741 | $0.005268 |
| www.bestbuy.com | batch-0016-1793728267516254149-68974cd71405274e.json | 200 | 0.990 | 49312 | $0.005378 |
| www.bestbuy.com | batch-0017-1793728269260832258-db5fb3a4aa4bdb61.json | 200 | 1.731 | 39924 | $0.004230 |
| www.bestbuy.com | batch-0018-1793728270239322009-168c51c5caa15828.json | 200 | 0.964 | 40499 | $0.004287 |
| www.bestbuy.com | batch-0019-1793728271124482051-8710531102678ce2.json | 200 | 0.867 | 41853 | $0.004469 |
| www.bestbuy.com | batch-0020-1793728271707704087-56e62dde31954027.json | 200 | 0.566 | 42597 | $0.004584 |
| www.bestbuy.com | batch-0021-1793728272547300677-d253a4471a817651.json | 200 | 0.824 | 42300 | $0.004524 |
| www.bestbuy.com | batch-0022-1793728273489746833-99bfa4e7de38edc5.json | 200 | 0.904 | 50226 | $0.005509 |
| www.bestbuy.com | batch-0023-1793728274591480027-fcf0b34f8f207203.json | 200 | 1.073 | 46987 | $0.005137 |
| www.bestbuy.com | batch-0024-1793728275483298010-b9c0516d085a5708.json | 200 | 0.877 | 42015 | $0.004485 |
| www.bestbuy.com | batch-0025-1793728276453707972-492914238a5e386b.json | 200 | 0.949 | 48791 | $0.005309 |
| www.bestbuy.com | batch-0026-1793728277249061689-9a7579476ed2f23a.json | 200 | 0.768 | 42261 | $0.004418 |
| www.bestbuy.com | batch-0027-1793728278048230395-b7b4f0298410e655.json | 200 | 0.755 | 56080 | $0.006254 |
| www.bestbuy.com | batch-0028-1793728278619986823-21fb5ae23a6a2fdd.json | 200 | 0.557 | 41030 | $0.004274 |
| www.bestbuy.com | batch-0029-1793728279462362796-d37c5a3fcb23919e.json | 200 | 0.805 | 50943 | $0.005595 |
| www.bestbuy.com | batch-0030-1793728280242486957-c7ac3dbf24a6a9f6.json | 200 | 0.751 | 44217 | $0.003390 |
| www.bestbuy.com | batch-0031-1793728281052769700-d4301bab192357be.json | 200 | 0.742 | 44344 | $0.003402 |
| www.bestbuy.com | batch-0032-1793728282110814726-7d321518c49bf53c.json | 200 | 1.018 | 50304 | $0.005501 |
| www.bestbuy.com | batch-0033-1793728282363634723-6304d3f31e6276d0.json | 200 | 0.229 | 10253 | $0.001135 |
| www.google.com | batch-0000-1793727879528095215-32c7fb80f4168084.json | 200 | 1.113 | 77439 | $0.008919 |
| www.google.com | batch-0000-1793728253262402863-380a8945edab5551.json | 200 | 1.441 | 102399 | $0.012044 |
| www.google.com | batch-0001-1793727880003697070-af64bfa6a03d2be3.json | 200 | 0.462 | 20957 | $0.002439 |
| www.google.com | batch-0001-1793728254591771531-f7fdc0c01f9b86d1.json | 200 | 1.317 | 73033 | $0.008520 |
| www.healthgrades.com | batch-0000-1793728177203827798-7071cb7c0676261b.json | 200 | 0.577 | 39843 | $0.004226 |
| www.healthgrades.com | batch-0001-1793728178257665255-321301102e10c91e.json | 200 | 1.038 | 58525 | $0.006578 |
| www.healthgrades.com | batch-0002-1793728179072177631-32bfe1bd471215f3.json | 200 | 0.801 | 53509 | $0.005888 |
| www.healthgrades.com | batch-0003-1793728179690905539-02c6c313c902d7f1.json | 200 | 0.545 | 54879 | $0.003553 |
| www.healthgrades.com | batch-0004-1793728180688956482-3ca7a81e99de554b.json | 200 | 0.927 | 52696 | $0.003335 |
| www.healthgrades.com | batch-0005-1793728181597021675-ffe147b916babf6f.json | 200 | 0.837 | 53426 | $0.003408 |
| www.healthgrades.com | batch-0006-1793728182814521470-b59e23d15e02f471.json | 200 | 1.146 | 53150 | $0.003381 |
| www.healthgrades.com | batch-0007-1793728183568128706-3c5beab33f1d0f9c.json | 200 | 0.683 | 66677 | $0.007586 |
| www.healthgrades.com | batch-0008-1793728184080030357-319ef7634eb674d8.json | 200 | 0.496 | 44452 | $0.004808 |
| www.healthgrades.com | batch-0009-1793728184830350462-f805a3aadd17660a.json | 200 | 0.743 | 37169 | $0.003922 |
| www.healthgrades.com | batch-0010-1793728185557031508-ac45d08a71d74a12.json | 200 | 0.720 | 39209 | $0.004175 |
| www.healthgrades.com | batch-0011-1793728186588435348-7c4be705dc771bee.json | 200 | 1.024 | 40426 | $0.004318 |
| www.healthgrades.com | batch-0012-1793728187269716014-c4f70735fcfb2d64.json | 200 | 0.672 | 44854 | $0.004834 |
| www.healthgrades.com | batch-0013-1793728188650565903-3a38439d1759d98a.json | 200 | 1.338 | 44340 | $0.004767 |
| www.healthgrades.com | batch-0014-1793728189670370790-eca26994d2d81eef.json | 200 | 0.974 | 44273 | $0.003227 |
| www.healthgrades.com | batch-0015-1793728190435136782-0d6a52bb41f38e58.json | 200 | 0.719 | 55591 | $0.006199 |
| www.healthgrades.com | batch-0016-1793728191516300247-c850f75bbf0c8693.json | 200 | 1.069 | 44983 | $0.004860 |
| www.healthgrades.com | batch-0017-1793728192397820304-44649b06811b2d6a.json | 200 | 0.855 | 34759 | $0.003692 |
| www.mayoclinic.org | batch-0000-1793727962801486966-f2c0625b7a8db657.json | 200 | 0.498 | 36775 | $0.003829 |
| www.mayoclinic.org | batch-0001-1793727963875238669-814fa23123508f74.json | 200 | 1.049 | 55994 | $0.006239 |
| www.mayoclinic.org | batch-0002-1793727964871972048-ae814e9f0db9cea0.json | 200 | 0.944 | 40504 | $0.004278 |
| www.mayoclinic.org | batch-0003-1793727966152303301-1e54f9edcf40a7a5.json | 200 | 1.205 | 42102 | $0.004493 |
| www.mayoclinic.org | batch-0004-1793727966679647549-a8192f03e4b8436a.json | 200 | 0.462 | 1496 | $0.000150 |
| www.qatarairways.com | batch-0000-1793727881526276979-8977b77c469b8e84.json | 200 | 1.328 | 60388 | $0.006808 |
| www.qatarairways.com | batch-0000-1793728252793330652-7b8e328f5774b8f1.json | 200 | 0.976 | 61916 | $0.006983 |
| www.qatarairways.com | batch-0000.json | 200 | 6.954 | 605172 | $0.149813 |
| www.qatarairways.com | batch-0001-1793727882154439066-e2511a121e636118.json | 200 | 0.618 | 34996 | $0.003640 |
| www.qatarairways.com | batch-0001-1793728253760188035-898c70e71794c35a.json | 200 | 0.955 | 38582 | $0.004096 |
| www.qatarairways.com | batch-0001.json | 200 | 0.731 | 36396 | $0.003813 |
| www.qatarairways.com | batch-0002-1793727883369238400-6e5b3713ab13f92d.json | 200 | 1.179 | 42402 | $0.004573 |
| www.qatarairways.com | batch-0002-1793728254418072170-6a9ce2079cbbf8f6.json | 200 | 0.648 | 62998 | $0.007129 |
| www.qatarairways.com | batch-0002.json | 200 | 1.016 | 40002 | $0.004274 |
| www.qatarairways.com | batch-0003-1793727884594826956-ce9dc3de87f2d881.json | 200 | 1.188 | 37187 | $0.003897 |
| www.qatarairways.com | batch-0003-1793728255125400841-6b019b66a88d46f4.json | 200 | 0.694 | 38513 | $0.004082 |
| www.qatarairways.com | batch-0003.json | 400 | 0.202 | 0 | $0.000000 |
| www.qatarairways.com | batch-0004-1793727885819951269-4811ee93f966ec5d.json | 200 | 1.188 | 37743 | $0.003980 |
| www.qatarairways.com | batch-0004-1793728255682190678-0e586a05091c3cc3.json | 200 | 0.548 | 42165 | $0.004537 |
| www.qatarairways.com | batch-0005-1793727887125907922-a572168ddc7704ca.json | 200 | 1.271 | 56010 | $0.006252 |
| www.qatarairways.com | batch-0005-1793728256901412473-8a4bb91fcb380a0d.json | 200 | 1.212 | 54979 | $0.006135 |
| www.qatarairways.com | batch-0006-1793727887683696600-57b9f8198a358505.json | 200 | 0.536 | 37072 | $0.003873 |
| www.qatarairways.com | batch-0006-1793728257714335825-493d30d915720a86.json | 200 | 0.806 | 43503 | $0.004698 |
| www.qatarairways.com | batch-0007-1793727889200278414-584b06b0d7f0dbb5.json | 200 | 1.494 | 87967 | $0.010269 |
| www.qatarairways.com | batch-0007-1793728258852462990-4e7f30787f307c32.json | 200 | 1.130 | 86391 | $0.010027 |
| www.qatarairways.com | batch-0008-1793727889824568211-823a4695529bf762.json | 200 | 0.587 | 38777 | $0.004107 |
| www.qatarairways.com | batch-0008-1793728259920219546-9ca0228f51c963d7.json | 200 | 1.030 | 70557 | $0.008083 |
| www.qatarairways.com | batch-0009-1793727891206996912-c765d2572f82dc91.json | 200 | 1.287 | 45118 | $0.004907 |
| www.qatarairways.com | batch-0009-1793728260774486590-056b8899c1670e43.json | 200 | 0.846 | 42078 | $0.004526 |
| www.qatarairways.com | batch-0010-1793727891682814539-d17841ddec27249f.json | 200 | 0.457 | 15324 | $0.001682 |
| www.qatarairways.com | batch-0010-1793728261291237169-568e63da726f9660.json | 200 | 0.484 | 40430 | $0.004319 |
| www.qatarairways.com | batch-0011-1793728261816005792-769f48c236b15f11.json | 200 | 0.518 | 28511 | $0.002999 |
| www.recreation.gov | batch-0000-1793727998150300100-d3d8bb0dbc83fa9a.json | 200 | 1.014 | 71348 | $0.008139 |
| www.recreation.gov | batch-0001-1793727999174892755-c87e97c0f7a97331.json | 200 | 0.970 | 64361 | $0.007279 |
| www.recreation.gov | batch-0002-1793728000235996611-363a89ab88cc49c8.json | 200 | 0.936 | 64417 | $0.003409 |
| www.recreation.gov | batch-0003-1793728001605793752-1f45ff6e0038bcd8.json | 200 | 0.919 | 64404 | $0.003407 |
| www.recreation.gov | batch-0004-1793728002538437551-be3dc54c6d3c2767.json | 200 | 0.650 | 64679 | $0.003435 |
| www.recreation.gov | batch-0005-1793728003636326335-00c8b07ba6842e6d.json | 200 | 0.943 | 64333 | $0.003400 |
| www.recreation.gov | batch-0006-1793728004876262420-1bb49a1836188f54.json | 200 | 0.981 | 64341 | $0.003401 |
| www.recreation.gov | batch-0007-1793728005990418060-593bebfd2a49f3c3.json | 200 | 0.756 | 64604 | $0.003427 |
| www.recreation.gov | batch-0008-1793728007437387325-396e6b9ab14428b8.json | 200 | 1.028 | 64447 | $0.003412 |
| www.recreation.gov | batch-0009-1793728009025540911-68c5c51cf1b27b90.json | 200 | 1.269 | 64318 | $0.003399 |
| www.recreation.gov | batch-0010-1793728010851089400-f6ad5c578ba01309.json | 200 | 1.364 | 64744 | $0.007333 |
| www.recreation.gov | batch-0011-1793728012471862746-af5e72c25cd924ef.json | 200 | 0.531 | 36881 | $0.003881 |
| www.recreation.gov | batch-0012-1793728013415024304-5e38c69d593ef234.json | 200 | 0.918 | 34377 | $0.003578 |
| www.recreation.gov | batch-0013-1793728014275037744-9eb1e6e1c7a0bf5f.json | 200 | 0.844 | 35456 | $0.003707 |
| www.recreation.gov | batch-0014-1793728015190016673-f1e3889b1de245a9.json | 200 | 0.890 | 36882 | $0.003866 |
| www.recreation.gov | batch-0015-1793728015891131694-7bb2ee287dcfd048.json | 200 | 0.671 | 36299 | $0.003807 |
| www.recreation.gov | batch-0016-1793728016939623078-ff1cd4c06de85d4b.json | 200 | 1.021 | 42353 | $0.004530 |
| www.recreation.gov | batch-0017-1793728017856463132-525b070743ca3811.json | 200 | 0.894 | 38869 | $0.004102 |
| www.recreation.gov | batch-0018-1793728018558428619-77f4b5f0edef1807.json | 200 | 0.661 | 37430 | $0.003931 |
| www.recreation.gov | batch-0019-1793728020161087094-5370aa0f63b59c75.json | 200 | 1.570 | 135893 | $0.016239 |
| www.recreation.gov | batch-0020-1793728022115047719-d6029aedef7f95d6.json | 200 | 1.604 | 129585 | $0.015453 |
| www.recreation.gov | batch-0021-1793728023876458623-b9c446f0d36acb2a.json | 200 | 1.234 | 129410 | $0.003961 |
| www.recreation.gov | batch-0022-1793728025854709217-52b390fa0909e1a0.json | 200 | 1.262 | 129805 | $0.004001 |
| www.recreation.gov | batch-0023-1793728027273274188-63deb6fe03e3678a.json | 200 | 0.807 | 130455 | $0.004066 |
| www.recreation.gov | batch-0024-1793728029691216184-a54423ef6c339ff1.json | 200 | 2.014 | 130643 | $0.004084 |
| www.recreation.gov | batch-0025-1793728031774818567-d2f72b8deb684f1d.json | 200 | 1.577 | 130569 | $0.004077 |
| www.recreation.gov | batch-0026-1793728033410218824-6c0931b66873de94.json | 200 | 0.944 | 130498 | $0.004070 |
| www.recreation.gov | batch-0027-1793728034978348395-93753bfbfb745ae1.json | 200 | 1.194 | 129935 | $0.004014 |
| www.recreation.gov | batch-0028-1793728036680574100-9c43578f772def17.json | 200 | 1.221 | 129896 | $0.004010 |
| www.recreation.gov | batch-0029-1793728038186365017-6d61e1c0cae57341.json | 200 | 1.116 | 129717 | $0.003992 |
| www.recreation.gov | batch-0030-1793728040666146911-0166dd10f5ac93c4.json | 200 | 1.308 | 130040 | $0.004024 |
| www.recreation.gov | batch-0031-1793728043062416748-5dc30ff761b44411.json | 200 | 1.379 | 130176 | $0.004038 |
| www.recreation.gov | batch-0032-1793728044327921229-0d3b55cf2fc7c855.json | 200 | 0.921 | 129921 | $0.004012 |
| www.recreation.gov | batch-0033-1793728045720337516-17c54c5f7994cfe6.json | 200 | 1.047 | 129950 | $0.004015 |
| www.recreation.gov | batch-0034-1793728047468135707-87815772f1d4a95f.json | 200 | 1.397 | 130082 | $0.004028 |
| www.recreation.gov | batch-0035-1793728048708768451-f25719ca3143d16e.json | 200 | 0.885 | 130023 | $0.004022 |
| www.recreation.gov | batch-0036-1793728050148655909-4e74024bad11489f.json | 200 | 1.029 | 129912 | $0.004011 |
| www.recreation.gov | batch-0037-1793728051538991320-cc8118068836d662.json | 200 | 1.021 | 130002 | $0.004020 |
| www.recreation.gov | batch-0038-1793728052753817282-1a00a561b5c751d7.json | 200 | 0.859 | 129692 | $0.003989 |
| www.recreation.gov | batch-0039-1793728053797641475-ae4c66414141a243.json | 200 | 0.689 | 129699 | $0.003990 |
| www.recreation.gov | batch-0040-1793728055351182656-eef58f8d4c6170fd.json | 200 | 1.208 | 129525 | $0.003973 |
| www.recreation.gov | batch-0041-1793728057021314116-dbab00cc55f25790.json | 200 | 1.323 | 129487 | $0.003969 |
| www.recreation.gov | batch-0042-1793728058574801646-fd96387f7929389e.json | 200 | 1.187 | 129595 | $0.003980 |
| www.recreation.gov | batch-0043-1793728059809224024-73a7982a5a80bd9e.json | 200 | 0.869 | 129722 | $0.003992 |
| www.recreation.gov | batch-0044-1793728061386167202-583a513d1cd11fd9.json | 200 | 1.097 | 129586 | $0.003979 |
| www.recreation.gov | batch-0045-1793728063028988273-07013e7b4c98cc04.json | 200 | 1.241 | 129536 | $0.003974 |
| www.recreation.gov | batch-0046-1793728064222973946-4a47ac90a4d1525e.json | 200 | 0.848 | 129486 | $0.003969 |
| www.recreation.gov | batch-0047-1793728066041083916-a4ca833846767e0e.json | 200 | 1.472 | 129632 | $0.003983 |
| www.recreation.gov | batch-0048-1793728067288821151-905eea6e10fb41fc.json | 200 | 0.900 | 130636 | $0.004084 |
| www.recreation.gov | batch-0049-1793728068938974003-0c9ea9887c24a9e4.json | 200 | 1.298 | 129661 | $0.003986 |
| www.recreation.gov | batch-0050-1793728070857606529-5d6f1cbc1e08a066.json | 200 | 1.574 | 129686 | $0.003989 |
| www.recreation.gov | batch-0051-1793728072185348408-21e368e9fa8f34f7.json | 200 | 0.941 | 129666 | $0.003987 |
| www.recreation.gov | batch-0052-1793728073603966301-9595fc12fcf5f13b.json | 200 | 1.066 | 137373 | $0.016426 |
| www.recreation.gov | batch-0053-1793728074598925110-f1f8babdbebad9a1.json | 200 | 0.953 | 15869 | $0.001638 |
| www.stubhub.com | batch-0000-1793727893339280502-c1694ae853f1e073.json | 200 | 1.384 | 43904 | $0.004760 |
| www.stubhub.com | batch-0001-1793727894187089362-65e9b48e320af0bb.json | 200 | 0.812 | 41506 | $0.004413 |
| www.stubhub.com | batch-0002-1793727895276910873-71cbf1aca6706f5a.json | 200 | 1.059 | 40300 | $0.004293 |
| www.stubhub.com | batch-0003-1793727895832650915-67bb112c7bd222ab.json | 200 | 0.537 | 39588 | $0.004230 |
| www.stubhub.com | batch-0004-1793727896955220878-d72e7b8f602bc0d0.json | 200 | 1.092 | 37443 | $0.003963 |
| www.stubhub.com | batch-0005-1793727897653257882-535f20c1cbaa8275.json | 200 | 0.665 | 36927 | $0.003901 |
| www.stubhub.com | batch-0006-1793727898670259383-5c628dde194b7623.json | 200 | 0.999 | 41570 | $0.004472 |
| www.stubhub.com | batch-0007-1793727899258832342-3a79ac8b2275eecb.json | 200 | 0.530 | 41341 | $0.004389 |
| www.stubhub.com | batch-0008-1793727900306030158-b4a3c92f34bf9e29.json | 200 | 0.921 | 44443 | $0.004836 |
| www.stubhub.com | batch-0009-1793727900905233171-9fac8b22c6d62e9b.json | 200 | 0.586 | 37220 | $0.003928 |
| www.stubhub.com | batch-0010-1793727901241382865-d271f77f2236863e.json | 200 | 0.311 | 6406 | $0.000709 |
| www.theweathernetwork.com | batch-0000-1793727917428005001-1f1c585e148705d3.json | 200 | 0.849 | 38551 | $0.004077 |
| www.theweathernetwork.com | batch-0001-1793727918624015930-ede883f554af286b.json | 200 | 1.174 | 44704 | $0.004824 |
| www.theweathernetwork.com | batch-0002-1793727919508261848-87a19d2b438c5b8f.json | 200 | 0.867 | 41659 | $0.004466 |
| www.theweathernetwork.com | batch-0003-1793727920747527747-ec105d06268f8603.json | 200 | 1.209 | 38097 | $0.004010 |
| www.theweathernetwork.com | batch-0004-1793727921894328337-60138fbceee1d579.json | 200 | 1.116 | 41775 | $0.004484 |
| www.theweathernetwork.com | batch-0005-1793727922913611475-3b0793b36225dfef.json | 200 | 0.999 | 41860 | $0.004467 |
| www.theweathernetwork.com | batch-0006-1793727923909901745-36fe1a0272a2eb63.json | 200 | 0.979 | 40390 | $0.004304 |
| www.theweathernetwork.com | batch-0007-1793727924554699583-5fafb391cbe9a24c.json | 200 | 0.611 | 58218 | $0.006509 |
| www.theweathernetwork.com | batch-0008-1793727925192282435-bcdae9fe587892db.json | 200 | 0.616 | 37027 | $0.003872 |
| www.theweathernetwork.com | batch-0009-1793727926550270964-5bc9be810af93a2b.json | 200 | 1.216 | 46477 | $0.005065 |
| www.theweathernetwork.com | batch-0010-1793727927286645498-4d025b7cd4481795.json | 200 | 0.719 | 47523 | $0.005183 |
| www.theweathernetwork.com | batch-0011-1793727928260947398-c0bb7bb4024700b3.json | 200 | 0.901 | 38883 | $0.004116 |
| www.theweathernetwork.com | batch-0012-1793727929608892527-a0b9cb7b17f27caf.json | 200 | 1.324 | 39154 | $0.004136 |
| www.theweathernetwork.com | batch-0013-1793727930614111145-5f1bbf55237b4511.json | 200 | 0.976 | 44937 | $0.004877 |
| www.theweathernetwork.com | batch-0014-1793727931154220204-364677b876650077.json | 200 | 0.519 | 44986 | $0.004871 |
| www.thumbtack.com | batch-0000-1793728076288060700-158014a5c97e8e93.json | 200 | 1.195 | 36485 | $0.003826 |
| www.thumbtack.com | batch-0001-1793728077138436618-8b24b9918a36eaaa.json | 200 | 0.844 | 45789 | $0.004980 |
| www.thumbtack.com | batch-0002-1793728078269681262-28e3a3909d3d8f39.json | 200 | 1.112 | 38549 | $0.004085 |
| www.thumbtack.com | batch-0003-1793728079173845479-78681961873142f3.json | 200 | 0.882 | 20259 | $0.002111 |

## Validation

Commands (from this worktree):
```sh
uv run --project jit python -m unittest discover -s jit/tests -v
uv run --project jit jit collect --tasks bench/omw-easy.json --out bench/results/recordings
uv run --project jit jit compile bench/results/recordings --out bench/results/atlas
uv run --project jit jit report
git diff --check
```

Replay: 33/33 generated functions returned schema-valid rows for their recorded search-action arguments (falling back to complete examples).

Failures: No generated-function replay failures.

## www.qatarairways.com

Task: Go to https://www.qatarairways.com/ and Find the weight of baggage allowance for economy class on Qatar Airways.

Hand check: **no** — The desktop retry still exposed no search input. No baggage-allowance search response was recorded; the remaining SDK function is an alert/content list.

Collection: navigate: https://www.qatarairways.com/en-us/homepage.html; search: No visible search input; click: Search unavailable; no result to click

SDK signatures:
```python
other_e_37beeb8c9db9(path_2: str) -> list[Row_e_37beeb8c9db9]
```

Search/suggestion/detail replay rows (first three; long strings shortened, HTML shown as text):

No generated search or suggestion endpoint; any available recorded detail call is assessed separately above.

## cookpad.com

Task: Go to https://cookpad.com/ and Browse recipes for gluten-free chocolate chip cookies that can be made without nuts.

Hand check: **yes** — The search SDK returns recorded HTML containing Vegan Gluten free Chocolate Chip Cookie by Shikha Yashu Jethi: vegetable margarine, banana compote, brown sugar, gluten-free yeast, rice flour and chocolate chips; 15 minutes, 15-18 servings. These listed ingredients satisfy the requested browse criteria. This is a content check, not an allergy-safety guarantee. The first clicked recipe contains peanut butter, so that detail call alone does not answer the task.

Collection: navigate: https://cookpad.com/us; search: https://cookpad.com/eng/search/gluten-free%20chocolate%20chip%20cookies; click: https://cookpad.com/eng/recipes/25529575?ref=search&search_term=gluten-free+chocolate+chip+cookies

SDK signatures:
```python
list_e_3db49cab7f7d(path_3: int, path_4: str) -> list[Row_e_3db49cab7f7d]
detail_e_4acecb4a0f3d(path_3: int, readonly: bool) -> list[Row_e_4acecb4a0f3d]
detail_e_5454a625f10b(path_3: int, ref: str, search_term: str) -> list[Row_e_5454a625f10b]
suggest_e_600561753bab(q: str) -> list[Row_e_600561753bab]
list_e_96c67499cd8b() -> list[Row_e_96c67499cd8b]
search_e_c259267dbbf6() -> list[Row_e_c259267dbbf6]
```

Search/suggestion/detail replay rows (first three; long strings shortened, HTML shown as text):

```json
{
  "id": "e_4acecb4a0f3d",
  "function": "detail_e_4acecb4a0f3d",
  "semantics": "detail",
  "template": "/us/recipes/{path_3}/reactions?readonly={readonly}",
  "arguments": [
    25529575,
    false
  ],
  "row_count": 1,
  "rows": [
    {
      "value": "\n\n<turbo-frame id=\"recipe_25529575_reactions_and_cooksnaps_top\">\n  <div id=\"reactions_section\">\n      <div class=\"normal-case text-cookpad-body-small text-cookpad-text-secondary mb-xs\">\n    <a data-turbo=\"true\" data-turbo-frame=\"modal_v2\" href=\"/us/recipes/25529575/reacters\">Jon Michelena and others reacted</a>\n  </div>\n\n    \n<ul class=\"flex flex-wrap items-center gap-xs nojs:hidden\"\ndata-controller=\"reactions\"\ndata-reactions-maximum-user-reactions-count-value=\"3\"\ndata-source-tracking-context=\"reactions\">\n  \n  <li class=\"reaction\"\n      data-action=\"turbo:before-fetch-response->reactions#handleReaction\"\n      data-reactions-target=\"reaction\"\n      data-emoji=\"😋\"\n      data-status=\"\">\n    <form data-turbo=\"true\" class=\"button_to\" method=\"post\" action=\"/us/recipes/25529575/reactions?for=recipe_reaction&amp;reaction%5Bemoji%5D=%F0%9F%98%8B&amp;size=sm&amp;user_id=32814759\"><button data-action=\"source-tracking#appendParams\" class=\"flex items-center h-md btn rounded-full py-0 px-sm text-cookpad-body-small text-cookpad-text-secondary border-transparent bg-cookpad-gray4 hover:bg-cookpad-gray5 focus:outline-none\" type=\"submit\">\n      <span class=\"btn__icon\">😋</span>\n      <span data-reactions-target=\"count\">6</span>\n</button><input type=\"hidden\" name=\"authenticity_token\" value=\"nodQErI_ycTBYtXreXq83vx2uUqhUIPLCpK-M0ypDn3dPn8uA6lCATHeQ3-v_rXr2i1chwWI3LY7NC22kVdz0g\" autocomplete=\"off\" /></form>  </li>\n\n  <li class=\"reaction\"\n      data-action=\"turbo:before-fetch-response->reactions#handleReaction\"\n      data-reactions-target=\"reaction\"\n      data-emoji=\"❤️\"\n      data-status=\"\">\n     [truncated]"
    }
  ],
  "ok": true
}
```

```json
{
  "id": "e_5454a625f10b",
  "function": "detail_e_5454a625f10b",
  "semantics": "detail",
  "template": "/eng/recipes/{path_3}?ref={ref}&search_term={search_term}",
  "arguments": [
    25529575,
    "search",
    "gluten-free chocolate chip cookies"
  ],
  "row_count": 1,
  "rows": [
    {
      "value": "Gluten Free Chocolate Chip Peanut Butter Oatmeal Cookies Recipe By Sonya Bankester Register or Log In Save and create recipes, send cooksnaps and more Search Premium Top Cooksnapped Recipes Top Viewed Recipes Premium Challenges FAQ Send Feedback Region Your Collection Your Collection To start creating your recipe library, please register or login . Gluten Free chocolate chip peanut butter oatmeal cookies Save this recipe to come back to it later. Add Cooksnap Unfollow Follow Add to folders Print Copy as text Share Copy URL Copied! Email Facebook Pin it Twitter more Report Recipe See report Edit recipe Delete Login Create a recipe Get the App Gluten Free chocolate chip peanut butter oatmeal cookies Sonya Bankester @LowerAlabama Stapleton, Alabama, United States These are really tasty.  As you can tell, I couldn’t wait to taste’m.  Gotta wait until they’re completely cool! march#2027 Read more These are really tasty.  As you can tell, I couldn’t wait to taste’m.  Gotta wait until they’re completely cool! march#2027 Read more Gluten Free chocolate chip peanut butter oatmeal cookies Sonya Bankester @LowerAlabama Stapleton, Alabama, United States These are really tasty.  As you can tell, I couldn’t wait to taste’m.  Gotta wait until they’re completely cool! march#2027 Read more These are really tasty.  As you can tell, I couldn’t wait to taste’m.  Gotta wait until they’re completely cool! march#2027 Read more Saved Saved Save Recipe Save this recipe to come back to it later. Save Recipe Edit recipe See report Add to folders Add Cooksnap Add Cooksnap Share Share Copy URL Copied!  [truncated]"
    }
  ],
  "ok": true
}
```

```json
{
  "id": "e_600561753bab",
  "function": "suggest_e_600561753bab",
  "semantics": "suggest",
  "template": "/us/suggestions.json?q={q}",
  "arguments": [
    ""
  ],
  "row_count": 1,
  "rows": [
    {
      "value": "",
      "url": "/us/users/search?event=search.suggestion",
      "description": "<div class=\"font-semibold flex autocomplete-suggestion-item p-sm \">\n  <svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" fill=\"none\" viewBox=\"0 0 24 24\" class=\"mr-xs font-normal mise-icon mise-icon-user\"><circle cx=\"12\" cy=\"7\" r=\"4\" stroke=\"currentColor\" stroke-linecap=\"round\" stroke-linejoin=\"round\" stroke-width=\"1.5\"></circle><path stroke=\"currentColor\" stroke-linecap=\"round\" stroke-linejoin=\"round\" stroke-width=\"1.5\" d=\"M15 14H9a4 4 0 0 0-4 4 2 2 0 0 0 2 2h10a2 2 0 0 0 2-2 4 4 0 0 0-4-4\"></path></svg>\n\n  <div>\n      Find friends: <span class=\"font-normal\"></span>...\n\n  </div>\n\n</div>\n",
      "url_2": null,
      "data_clickLog_params_event": null,
      "data_clickLog_params_keyword": null,
      "data_clickLog_params_search_bar_input": null,
      "data_clickLog_params_suggestion_type": null,
      "id": null
    }
  ],
  "ok": true
}
```

```json
{
  "id": "e_c259267dbbf6",
  "function": "search_e_c259267dbbf6",
  "semantics": "search",
  "template": "/eng/search/gluten-free%20chocolate%20chip%20cookies",
  "arguments": [],
  "row_count": 1,
  "rows": [
    {
      "value": "• swerve brown sugar • lakanto monk fruit sugar • vanilla • baking powder • baking soda • salt • vegan chocolate chips 25 mins 18 servings kelsey schoendorf Save this recipe to come back to it later. Vegan Gluten free Chocolate Chip Cookie Save this recipe to come back to it later. Vegetable margarine • compote of banana • Brown sugar • yeast gluten-free • Rice flour • chocolate chips 15 minutes 15-18 servings Shikha Yashu Jethi Save this recipe to come back to it later. Ali’s Gluten-Free, Dairy-Free Chocolate Chip Coconut Rum Cookies Save this recipe to come back to it later. shortening • large eggs • butter flavoring • vanilla flavoring • coconut Rum (Malibu or Parrot Bay) • granulated sugar • light brown sugar (packed) • coarse Kosher salt • baking powder • gluten-free all-purpose flour • semi-sweet chocolate chips (more or less as desired) • sweetened coconut flakes Prep: 30-60 min. Bake: 10-11 min. About 36 cookies RJ Penn Save this recipe to come back to it later. Chocolate Cookies Save this recipe to come back to it later. Gluten free flour • chocolate chips 90% dark • Chocolate Peanut butter • Large egg • water 50 min 24 servings Sara Ekmen Save this recipe to come back to it later. SF, Gluten Free, Vegatarian, Cashew flour Choc. Chip cookies Save this recipe to come back to it later. large eggs • MCT oil or Olive Oil • Stevia for Baking • vanilla • cashew flour • baking powder • xanthan gum • salt • Believe sugar free Semi-sweet chocolate chips 7 mins 24 servings Bayou Creek Farmstead Save this recipe to come back to it later. Gluten-Free Chocolate Chip Cookies Sav [truncated]"
    }
  ],
  "ok": true
}
```

## umich.edu

Task: Go to https://umich.edu/ and Find the way to give a gift to UM-Dearborn.

Hand check: **no** — The UM-Dearborn search returns academic programs and campus links, not a gift/donation route. The clicked result is on ssw.umich.edu and cannot be emitted in the umich.edu same-origin atlas.

Collection: navigate: https://umich.edu/; search: https://umich.edu/search/?keywords=UM-Dearborn; click: https://ssw.umich.edu/academic-programs/undergraduate/dearborn

SDK signatures:
```python
search_e_7efb71950e0e(keywords: str) -> list[Row_e_7efb71950e0e]
other_e_f25a8bf96688() -> list[Row_e_f25a8bf96688]
```

Search/suggestion/detail replay rows (first three; long strings shortened, HTML shown as text):

```json
{
  "id": "e_7efb71950e0e",
  "function": "search_e_7efb71950e0e",
  "semantics": "search",
  "template": "/search/?keywords={keywords}",
  "arguments": [
    "UM-Dearborn"
  ],
  "row_count": 1,
  "rows": [
    {
      "value": "University of Michigan Skip global navigation University of Michigan Report Sexual Misconduct, Discrimination and Harassment Search for: Search Quick Links Academic Calendar Canvas Directory Email Email — UMHS Library Catalog Maps & Directions Schools & Colleges Wolverine Access For: Prospective Students Current Students Faculty & Staff Parents Alumni Main Menu Home About Academics Life at Michigan Athletics Research Health & Medicine Initiatives Giving Search Keywords Search Results Our integrated web and directory search rquires JavaScript to display web search results.  Please enable javascript or use our google hosted search . University of Michigan Ann Arbor Dearborn Flint © 2026 The Regents of the University of Michigan 1109 Geddes Ave., Ann Arbor, MI 48109-1079 Privacy Notice Phone +1 (734) 764-1817 Contact us Careers Facebook X (twitter) Bluesky YouTube Instagram TikTok LinkedIn"
    }
  ],
  "ok": true
}
```

## www.google.com

Task: Go to https://www.google.com/finance/ and Find the 5-day price chart for Bitcoin.

Hand check: **no** — Bitcoin search resolved to the QBTC Toronto fund, then a related BTCC fund. The emitted detail response is an empty HTML body; no Bitcoin five-day chart data was available from this recording.

Collection: navigate: https://www.google.com/finance/; search: https://www.google.com/finance/quote/QBTC:TSE; click: https://www.google.com/finance/quote/BTCC:TSE

SDK signatures:
```python
detail_e_ab05dbbd5d2e() -> list[Row_e_ab05dbbd5d2e]
```

Search/suggestion/detail replay rows (first three; long strings shortened, HTML shown as text):

```json
{
  "id": "e_ab05dbbd5d2e",
  "function": "detail_e_ab05dbbd5d2e",
  "semantics": "detail",
  "template": "/finance/quote/QBTC:TSE",
  "arguments": [],
  "row_count": 1,
  "rows": [
    {
      "value": ""
    }
  ],
  "ok": true
}
```

## www.stubhub.com

Task: Go to https://www.stubhub.com/ and Show theatre events for Las Vegas and select one.

Hand check: **no** — Las Vegas search rows list sports and venues, and the first click opens Las Vegas Raiders. They do not establish theatre events or the requested selected theatre event.

Collection: navigate: https://www.stubhub.com/; search: https://www.stubhub.com/secure/Search?q=Las+Vegas&searchGuid=05758BCC-291F-48FE-8E5E-7A69911C97B6; click: https://www.stubhub.com/las-vegas-raiders-tickets/performer/139?agqi=da107d8a-f200-476a-9ab0-d9215270ccda&agi=stubhub-v2&agut=c70c297f-b7d5-4480-9a9a-702c96e20772

SDK signatures:
```python
other_e_0e809f9cc9a8() -> list[Row_e_0e809f9cc9a8]
list_e_1a14603234af(path_3: int, agi: str, agqi: str, agut: str) -> list[Row_e_1a14603234af]
search_e_33bf82b2591c(q: str, searchGuid: str) -> list[Row_e_33bf82b2591c]
```

Search/suggestion/detail replay rows (first three; long strings shortened, HTML shown as text):

```json
{
  "id": "e_33bf82b2591c",
  "function": "search_e_33bf82b2591c",
  "semantics": "search",
  "template": "/secure/Search?q={q}&searchGuid={searchGuid}",
  "arguments": [
    "Las Vegas",
    "05758BCC-291F-48FE-8E5E-7A69911C97B6"
  ],
  "row_count": 1,
  "rows": [
    {
      "value": "Buy sports, concert and theater tickets on StubHub!"
    }
  ],
  "ok": true
}
```

## www.theweathernetwork.com

Task: Go to https://www.theweathernetwork.com/ and Check the current wind speed in Calgary, Alberta.

Hand check: **no** — Calgary detail HTML replays, but its wind section says No Data Available / Wind --. Relevant JSON calls on other origins are excluded by the same-origin rule. No wind-speed answer is available.

Collection: navigate: https://www.theweathernetwork.com/en; search: https://www.theweathernetwork.com/en; click: https://www.theweathernetwork.com/en/city/ca/alberta/calgary/current

SDK signatures:
```python
other_e_2075a9a768ac() -> list[Row_e_2075a9a768ac]
detail_e_214c5251f359() -> list[Row_e_214c5251f359]
```

Search/suggestion/detail replay rows (first three; long strings shortened, HTML shown as text):

```json
{
  "id": "e_214c5251f359",
  "function": "detail_e_214c5251f359",
  "semantics": "detail",
  "template": "/en/city/ca/alberta/calgary/current",
  "arguments": [],
  "row_count": 1,
  "rows": [
    {
      "value": "Calgary, AB Current Weather - The Weather Network The Weather Network Weather Maps News Video | Welcome Current ⋮ Current Hourly 7 Days 14 Days Weekend Monthly Precipitation Temperature Wind Temperature Unit Selection ° Celsius ° Fahrenheit Calgary, AB Current Weather Calgary, AB Updated 9 minutes ago 9 ° C Clear Feels 7 H: 12 ° L: -1 ° Hourly Full 72 hours 12pm 7 ° Feels 5 20% 1pm 9 ° Feels 7 20% 2pm 11 ° Feels 10 20% 3pm 12 ° Feels 11 20% 4pm 11 ° Feels 10 20% Partly sunny in the afternoon remaining partly cloudy in the evening. Today’s Conditions -- Sunrise -- Sunset -- No Data Available Wind -- Gust: -- No Data Available Pressure -- No Data Available Humidity -- No Data Available Visibility -- No Data Available Ceiling -- No Data Available Yesterday -- No Data Available 7 Days All 7 days 14 Days All 14 days Watch videos Content continues below Radar Map See all maps Content continues below Severe weather may have been a factor in Sunday's tragic Florida plane crash Read more Content continues below Content continues below Weather for more locations Vacation Schools Ski Airports Cottage Attractions Parks Golf Camping Beaches Marine Content continues below Support Help Centre Privacy Policy Terms Of Use AI Code of Ethics Accessibility and Accommodation Manage My Consent Careers Advertise with Us About Us Political Advertising Registry Weather Tools The Weather Network for Business About Our Mobile Apps Android App IOS App TV Apps FAST Channels MétéoMédia Pelmorex Corp ElTiempo Otempo Clima Alert Ready Follow Us Canada's #1 most trusted weather brand and news source* *2026 [truncated]"
    }
  ],
  "ok": true
}
```

## www.mayoclinic.org

Task: Go to https://www.mayoclinic.org/ and What are the Symptoms and causes of fever?

Hand check: **no** — The emitted suggestion endpoint returns Fever and related disease names, not symptoms and causes. The first clicked result is Valley fever. Other captured responses were not eligible generated data endpoints.

Collection: navigate: https://www.mayoclinic.org/; search: https://www.mayoclinic.org/diseases-conditions/search-results?q=fever; click: https://www.mayoclinic.org/diseases-conditions/valley-fever/symptoms-causes/syc-20378761

SDK signatures:
```python
suggest_e_32ca34d93d46() -> list[Row_e_32ca34d93d46]
```

Search/suggestion/detail replay rows (first three; long strings shortened, HTML shown as text):

```json
{
  "id": "e_32ca34d93d46",
  "function": "suggest_e_32ca34d93d46",
  "semantics": "suggest",
  "template": "/api/en/diseases-conditions/search-suggest/fever",
  "arguments": [],
  "row_count": 5,
  "rows": [
    {
      "name": "Fever",
      "description": "<b>Fever</b>"
    },
    {
      "name": "Hay fever",
      "description": "Hay <b>fever</b>"
    },
    {
      "name": "Rheumatic fever",
      "description": "Rheumatic <b>fever</b>"
    }
  ],
  "ok": true
}
```

## www.recreation.gov

Task: Go to https://www.recreation.gov/ and Open the most helpful 5-star reviews of Alpine Ridge.

Hand check: **no** — Search and suggestion SDKs return Alpine Ridge (233415), descriptive content and aggregate rating, but no most-helpful five-star review rows or recorded review-sort call.

Collection: navigate: https://www.recreation.gov/; search: https://www.recreation.gov/search?q=Alpine%20Ridge; click: https://www.recreation.gov/search?q=Alpine%20Ridge

SDK signatures:
```python
search_e_2e844f7f64aa(q: str) -> list[Row_e_2e844f7f64aa]
suggest_e_50808b404233(geocoder: bool, q: str) -> list[Row_e_50808b404233]
search_e_7ddf41a294c9(exact: bool, fq: str, q: str, radius: int, size: int, sort: str, start: int) -> list[Row_e_7ddf41a294c9]
other_e_8ed443d43ec2() -> list[Row_e_8ed443d43ec2]
search_e_eb4ee10aa70b(end_date: str, fq: list, include_notreservable: bool, include_partially_available: bool, include_unavailable: bool, lat: float, lng: float, location: str, radius: int, size: int, sort: str, start: int, start_date: str) -> list[Row_e_eb4ee10aa70b]
```

Search/suggestion/detail replay rows (first three; long strings shortened, HTML shown as text):

```json
{
  "id": "e_2e844f7f64aa",
  "function": "search_e_2e844f7f64aa",
  "semantics": "search",
  "template": "/search?q={q}",
  "arguments": [
    "Alpine Ridge"
  ],
  "row_count": 1,
  "rows": [
    {
      "value": "700+ Search Results for \"Alpine Ridge\" - Book Online Search Results near ALPINE RIDGE, Amity, Arkansas Alpine Ridge Degray Lake Near Amity, Arkansas Ouachita National Forest USDA Forest Service Near Hot Springs, Arkansas Hot Springs National Park National Park Service Near Hot Springs, Arkansas Arlie Moore Degray Lake Near Amity, Arkansas Arlie Moore Day Use Degray Lake Near Bismarck, Arkansas Caddo Drive Degray Lake Near Bismarck, Arkansas Caddo Drive Day Use Degray Lake Near Caddo Valley, Arkansas Edgewood Degray Lake Near Bismarck, Arkansas Oak Bower Group Use Area Degray Lake Near Bismarck, Arkansas Shouse Ford Degray Lake Near Amity, Arkansas Iron Mountain Degray Lake Near Arkadelphia, Arkansas Highway 7 Recreation Area Degray Lake Near Caddo Valley, Arkansas Degray Lake US Army Corps of Engineers Near Arkadelphia, Arkansas Lower Lake Recreation Area Degray Lake Near Caddo Valley, Arkansas Charlton Recreation Area Ouachita National Forest Near Hot Springs, Arkansas Crystal Springs (AR) Day-Use Lake Ouachita Near Royal, Arkansas Crystal Springs (AR) Lake Ouachita Near Royal, Arkansas Gulpha Gorge Campground Hot Springs National Park Near Hot Springs, Arkansas Avery Lake Ouachita Near Hot Springs National Park, Arkansas Spillway (Lake Ouachita) Lake Ouachita Near Royal, Arkansas Stephens Park Lake Ouachita Near Mountain Pine, Arkansas Stephens Park Day-Use Lake Ouachita Near Mountain Pine, Arkansas Lake Ouachita US Army Corps of Engineers Near Mountain Pine, Arkansas Brady Mountain Day-Use Lake Ouachita Near Royal, Arkansas Brady Mountain Lake Ouachita Near Royal, Arkans [truncated]"
    }
  ],
  "ok": true
}
```

```json
{
  "id": "e_50808b404233",
  "function": "suggest_e_50808b404233",
  "semantics": "suggest",
  "template": "/api/search/suggest?geocoder={geocoder}&q={q}",
  "arguments": [
    true,
    "Alpine Ridge"
  ],
  "row_count": 5,
  "rows": [
    {
      "campsite_reserve_type": [
        "Site-Specific"
      ],
      "campsite_type_of_use": [
        "Overnight"
      ],
      "city": "Amity",
      "country_code": "United States",
      "id": "233415",
      "entity_type": "campground",
      "is_inventory": true,
      "lat": "34.25861110000000",
      "lng": "-93.22833330000000",
      "name": "ALPINE RIDGE",
      "id_2": "130",
      "org_name": "US Army Corps of Engineers",
      "id_3": "149",
      "parent_entity_type": "recarea",
      "parent_name": "Degray Lake",
      "url": "https://cdn.recreation.gov/public/2020/10/22/12/31/233415_73e8dcfa-d56b-4e75-b2f0-b6b383b6373a_700.webp",
      "reservable": true,
      "state_code": "Arkansas",
      "title": "ALPINE RIDGE",
      "type": "STANDARD"
    },
    {
      "campsite_reserve_type": [
        "Site-Specific"
      ],
      "campsite_type_of_use": [
        "Overnight",
        "Day"
      ],
      "city": "De Queen",
      "country_code": "United States",
      "id": "232671",
      "entity_type": "campground",
      "is_inventory": true,
      "lat": "34.09772200000000",
      "lng": "-94.41515099999999",
      "name": "PINE RIDGE",
      "id_2": "130",
      "org_name": "US Army Corps of Engineers",
      "id_3": "534",
      "parent_entity_type": "recarea",
      "parent_name": "Dequeen Lake",
      "url": "https://cdn.recreation.gov/public/2018/09/07/19/45/232671_ad2dc604-cbc1-4857-80b8-4f3b132df3b9_700.webp",
      "reservable": true,
      "state_code": "Arkansas",
      "title": "PINE RIDGE",
      "type": "STANDARD"
    },
    {
      "campsite_reserve_type": null,
      "campsite_type_of_use": [
        "na"
      ],
      "city": "De Queen",
      "country_code": "United States",
      "id": "AP26788",
      "entity_type": "activitypass",
      "is_inventory": true,
      "lat": "34.10451000000000",
      "lng": "-94.39322000000000",
      "name": "Pine Ridge Day Use Pass",
      "id_2": "130",
      "org_name": "US Army Corps of Engineers",
      "id_3": "534",
      "parent_entity_type": "recarea",
      "parent_name": "Dequeen Lake",
      "url": null,
      "reservable": true,
      "state_code": "Arkansas",
      "title": "Pine Ridge Day Use Pass",
      "type": "Activity Pass"
    }
  ],
  "ok": true
}
```

```json
{
  "id": "e_7ddf41a294c9",
  "function": "search_e_7ddf41a294c9",
  "semantics": "search",
  "template": "/api/search/geo?exact={exact}&fq={fq}&q={q}&radius={radius}&size={size}&sort={sort}&start={start}",
  "arguments": [
    false,
    "-entity_type:(tour OR timedentry_tour)",
    "Alpine Ridge",
    165,
    200,
    "score",
    0
  ],
  "row_count": 158,
  "rows": [
    {
      "count": 1,
      "aggregate_cell_coverage": 2.479768790261594,
      "rating": 4.4362745,
      "count_2": 1,
      "campsite_reserve_type": [
        "Site-Specific"
      ],
      "campsite_type_of_use": [
        "Overnight"
      ],
      "count_3": "48",
      "city": "Amity",
      "country_code": "United States",
      "description": "Alpine Ridge Campground sits on the banks of DeGray Lake in the foothills of the Quachita Mountains. The lake attracts visitors far and wide for fishing tournaments, triathlons, water sports and more.\nThe DeGray Lake Resort State Park offers golf cou",
      "distance": "0.00",
      "id": "233415",
      "entity_type": "campground",
      "date": "2018-09-30T00:00:00Z",
      "has_lottery": false,
      "id_2": "233415_asset",
      "latitude": "34.25861110000000",
      "longitude": "-93.22833330000000",
      "name": "ALPINE RIDGE",
      "rating_2": 204,
      "id_3": "130",
      "org_name": "US Army Corps of Engineers",
      "id_4": "149",
      "parent_name": "Degray Lake",
      "url": "https://cdn.recreation.gov/public/2020/10/22/12/31/233415_73e8dcfa-d56b-4e75-b2f0-b6b383b6373a_700.webp",
      "price": 24,
      "price_2": 24,
      "price_3": "night",
      "reservable": true,
      "state_code": "Arkansas",
      "type": "STANDARD",
      "count_4": null,
      "count_5": null,
      "count_6": null,
      "id_5": null
    },
    {
      "count": null,
      "aggregate_cell_coverage": null,
      "rating": null,
      "count_2": null,
      "campsite_reserve_type": null,
      "campsite_type_of_use": [
        "na"
      ],
      "count_3": null,
      "city": "Hot Springs",
      "country_code": "United States",
      "description": null,
      "distance": "32.37",
      "id": "1037",
      "entity_type": "recarea",
      "date": "2018-09-30T00:00:00Z",
      "has_lottery": false,
      "id_2": "1037_asset",
      "latitude": "34.51130000000000",
      "longitude": "-93.05320000000000",
      "name": "Ouachita National Forest",
      "rating_2": null,
      "id_3": "131",
      "org_name": "USDA Forest Service",
      "id_4": null,
      "parent_name": null,
      "url": "https://cdn.recreation.gov/public/2018/08/28/18/22/1037_2920123d-8b4b-43ab-bfa1-d48775287708_700.webp",
      "price": null,
      "price_2": null,
      "price_3": null,
      "reservable": true,
      "state_code": "Arkansas",
      "type": "Rec Area",
      "count_4": "5",
      "count_5": null,
      "count_6": null,
      "id_5": null
    },
    {
      "count": null,
      "aggregate_cell_coverage": null,
      "rating": null,
      "count_2": null,
      "campsite_reserve_type": null,
      "campsite_type_of_use": [
        "na"
      ],
      "count_3": null,
      "city": "Hot Springs",
      "country_code": "United States",
      "description": "Hot Springs National Park has a rich cultural past. The grand architecture of our historic bathhouses is equally matched by the natural curiosities that have been drawing people here for hundreds of years. Ancient thermal springs, mountain views, inc",
      "distance": "33.18",
      "id": "2760",
      "entity_type": "recarea",
      "date": "2018-09-30T00:00:00Z",
      "has_lottery": false,
      "id_2": "2760_asset",
      "latitude": "34.52414400000000",
      "longitude": "-93.06332900000000",
      "name": "Hot Springs National Park",
      "rating_2": null,
      "id_3": "128",
      "org_name": "National Park Service",
      "id_4": null,
      "parent_name": null,
      "url": "https://cdn.recreation.gov/public/2020/10/05/17/17/2760_79566141-1b2c-4f31-aff5-8aea4ec297f2_1440.webp",
      "price": null,
      "price_2": null,
      "price_3": null,
      "reservable": true,
      "state_code": "Arkansas",
      "type": "Rec Area",
      "count_4": "1",
      "count_5": null,
      "count_6": null,
      "id_5": null
    }
  ],
  "ok": true
}
```

```json
{
  "id": "e_eb4ee10aa70b",
  "function": "search_e_eb4ee10aa70b",
  "semantics": "search",
  "template": "/api/search?end_date={end_date}&fq={fq}&include_notreservable={include_notreservable}&include_partially_available={include_partially_available}&include_unavailable={include_unavailable}&lat={lat}&lng={lng}&location={location}&radius={radius}&size={size}&sort={sort}&start={start}&start_date={start_date}",
  "arguments": [
    "2026-11-08T00:00:00.000Z",
    [
      "campsite_type_of_use:Overnight",
      "campsite_type_of_use:na",
      "entity_type:campground"
    ],
    false,
    false,
    false,
    38.0321,
    -78.489,
    "Charlottesville, Virginia",
    2000,
    10,
    "available",
    0,
    "2026-11-06T00:00:00.000Z"
  ],
  "row_count": 10,
  "rows": [
    {
      "activities": [
        {
          "activity_description": "",
          "activity_fee_description": "",
          "activity_id": 0,
          "activity_name": "Fishing"
        },
        {
          "activity_description": "",
          "activity_fee_description": "",
          "activity_id": 0,
          "activity_name": "Photography"
        },
        {
          "activity_description": "",
          "activity_fee_description": "",
          "activity_id": 0,
          "activity_name": "Wilderness"
        }
      ],
      "addresses": [
        {
          "address_type": "Mailing",
          "city": "Triangle",
          "country_code": "",
          "postal_code": "22172",
          "state_code": "VA",
          "street_address1": "18100 Park Headquarters Rd.",
          "street_address2": "",
          "street_address3": ""
        },
        {
          "address_type": "Physical",
          "city": "",
          "country_code": "",
          "postal_code": "",
          "state_code": "",
          "street_address1": "Directions: From the park entrance, follow Rt. 619 or Joplin Road for just under 3 miles north past the American Legion sign. At mile marker 22, the entrance to the backcountry area is the first left at the top of a slight hill. A small brown sign points left to the entrance of the backcountry area. It is a gated small gravel parking area with a pit toilet. The gate is not locked; please shut it behind you. Do not follow GPS applications to Chopawamsic Backcountry Area as they will sometimes take you onto military roads that are not public access.",
          "street_address2": "",
          "street_address3": ""
        }
      ],
      "aggregate_cell_coverage": 2.555555635028415,
      "availability": "available",
      "count": 8,
      "date": [
        {
          "end_date": "2026-11-08T00:00:00Z",
          "start_date": "2026-11-06T00:00:00Z"
        }
      ],
      "rating": 4.368421,
      "campsite_reserve_type": [
        "Site-Specific"
      ],
      "campsite_type_of_use": [
        "Overnight"
      ],
      "count_2": "8",
      "city": "Triangle",
      "country_code": "United States",
      "description": "Looking for some peace and quiet? Want to get back to nature, listen to the sounds of the nocturnal world, or simplify your life? Then come experience primitive camping at Prince William Forest Park’s Chopawamsic Backcountry Area.  Chopawamsic (chop-uh-WAHM-zik), Algonquian for “small, divided river flats”, consists of about 400 acres (162 ha) of backcountry with a wilderness-like feel in a remote area of Prince William Forest Park. Within this tract of land, there are eight designated hike in campsites. Campsites are accessible from a two-mile (3.2 km) loop trail.  Chopawamsic Backcountry Area limits camping to six people or one family unit per site. Chopawamsic is not designed for group camping, which is available at  Turkey Run Ridge Group Campground .  The northern side of Breckenridge Reservoir is accessible by trail from the Chopawamsic Backcountry Area for  fishing.  Chopawamsic Backcountry Area is located in Prince William Forest Park, which preserves approximately 15,000 acres (6070 ha) including a major portion of the Quantico Creek watershed. The area is the largest example of a piedmont forest ecosystem, the piedmont being the geographic plateau between the Appalachian Mountains and the Atlantic coast. The park represents one of the largest parcels of undeveloped land in the area and is the National Park Service's third largest unit in Virginia.  Various geological outcroppings, winding creeks, gently rolling slopes and man-made lakes make wonderful destinations for any adventurous visitor.    The park is home to many  animals  including 46 species of mammals, 2 [truncated]",
      "description_2": "<p><strong>To get to the backcountry area:</strong>  </p><p>From the park entrance, follow Rt. 619 or Joplin Road for around 2 miles north past the American Legion sign. Almost immediately after you pass mile marker 22, the entrance to the backcountry area is the first left at the top of a slight hill. It is a gated small gravel parking area with a pit toilet. The gate is not locked; please shut it behind you. <strong>Do not follow GPS applications to Chopawamsic Backcountry Area as they will sometimes take you onto military roads that are not public access.</strong></p><p></p><p><strong>To get to the main park entrance:</strong></p><p>From Washington, D.C., and points north, take I-95 south to exit 150-B toward VA Route 619/Joplin Road. The park entrance is the second right, continue up the road 2 miles to the gravel parking area for the Chopawamsic Backcountry Area on the left near mile marker 22.</p><p>From Fredericksburg, Virginia, and points south, take I-95 north to exit 150 toward VA Route 619/Joplin Road. Turn left at the bottom of the exit ramp and continue on VA Route 619 West approximately 1/4 mile to the park entrance. </p><p>Washington Dulles International Airport and Ronald Reagan Washington National Airport are approximately 45 minutes drive-time from Prince William Forest Park. Baltimore/Washington International Airport and Richmond International Airport are 90 minutes away. </p><p>There is no bus service near the park. Local commuter buses may be available near the park via the PRTC system. Amtrak and Virginia Railway Express services are available in nearb [truncated]",
      "price": "111.12",
      "id": "259170",
      "entity_type": "campground",
      "date_2": "2018-09-30T00:00:00Z",
      "has_lottery": false,
      "description_3": "Looking for some peace and quiet? Want to get back to nature, listen to the sounds of the nocturnal world, or simplify your life? Then come experience primitive camping at Prince William Forest Park’s Chopawamsic Backcountry Area.  Chopawamsic (chop-uh-WAHM-zik), Algonquian for “small, divided river flats”, consists of about 400 acres (162 ha) of backcountry with a wilderness-like feel in a remote area of Prince William Forest Park. Within this tract of land, there are eight designated hike in campsites. Campsites are accessible from a two-mile (3.2 km) loop trail.  Chopawamsic Backcountry Area limits camping to six people or one family unit per site. Chopawamsic is not designed for group camping, which is available at  Turkey Run Ridge Group Campground .  The northern side of Breckenridge Reservoir is accessible by trail from the Chopawamsic Backcountry Area for  fishing.  Chopawamsic Backcountry Area is located in Prince William Forest Park, which preserves approximately 15,000 acres (6070 ha) including a major portion of the Quantico Creek watershed. The area is the largest example of a piedmont forest ecosystem, the piedmont being the geographic plateau between the Appalachian Mountains and the Atlantic coast. The park represents one of the largest parcels of undeveloped land in the area and is the National Park Service's third largest unit in Virginia.  Various geological outcroppings, winding creeks, gently rolling slopes and man-made lakes make wonderful destinations for any adventurous visitor.    The park is home to many  animals  including 46 species of mammals, 2 [truncated]",
      "id_2": "259170_asset",
      "latitude": "38.55876100000000",
      "url": [
        {
          "description": "Chopawamsic Backcountry Area Information",
          "link_type": "",
          "title": "Chopawamsic Backcountry Area Information",
          "url": "https://www.nps.gov/prwi/planyourvisit/backcountrycamping.htm"
        }
      ],
      "longitude": "-77.40691000000000",
      "name": "Chopawamsic Backcountry Camping Permits",
      "description_4": [
        {
          "text": "<p><strong>Open fires such as campfires are strictly prohibited. </strong>All cooking must be done on camp stoves.</p>\n",
          "type": "warning"
        },
        {
          "text": "<p><strong>Pets are prohibited</strong> in the Chopawamsic Backcountry Area to preserve a wilder experience, without the impact of domesticated animals on wildlife viewing and the natural soundscape.</p>\n",
          "type": "warning"
        },
        {
          "text": "<p><strong>Directions</strong>: From the park entrance, follow Rt. 619 or Joplin Road for just under 3 miles north past the American Legion sign. At mile marker 22, the entrance to the backcountry area is the first left at the top of a slight hill. A small brown sign points left to the entrance of the backcountry area. It is a gated small gravel parking area with a pit toilet. The gate is not locked; please shut it behind you. <strong>Do not follow GPS applications to Chopawamsic Backcountry Area as they will sometimes take you onto military roads that are not public access.</strong></p>",
          "type": "warning"
        }
      ],
      "rating_2": 19,
      "url_2": "https://www.nps.gov/prwi/planyourvisit/backcountrycamping.htm",
      "id_3": "128",
      "org_name": "National Park Service",
      "id_4": "2896",
      "parent_name": "Prince William Forest Park",
      "parent_type": "recarea",
      "url_3": "https://cdn.recreation.gov/public/2022/09/21/16/36/259170_f68d791f-0577-46e0-a6b6-4b6627455319_700.webp",
      "reservable": true,
      "state_code": "Virginia",
      "time_zone": "America/New_York",
      "type": "ITINERARY_SINGLE",
      "count_3": null,
      "count_4": null,
      "campsite_equipment_name": null,
      "campsite_max_vehicle_length": null,
      "price_2": null,
      "price_3": null,
      "price_4": null
    },
    {
      "activities": [
        {
          "activity_description": "",
          "activity_fee_description": "",
          "activity_id": 0,
          "activity_name": "Day Use Area"
        },
        {
          "activity_description": "",
          "activity_fee_description": "",
          "activity_id": 0,
          "activity_name": "Hiking"
        },
        {
          "activity_description": "",
          "activity_fee_description": "",
          "activity_id": 0,
          "activity_name": "Fishing"
        }
      ],
      "addresses": [
        {
          "address_type": "Default",
          "city": "Triangle",
          "country_code": "USA",
          "postal_code": "22172",
          "state_code": "VA",
          "street_address1": "VISITOR CENTER",
          "street_address2": "18170 PARK ENTRANCE ROAD",
          "street_address3": ""
        }
      ],
      "aggregate_cell_coverage": 2.012048206176145,
      "availability": "available",
      "count": 21,
      "date": [
        {
          "end_date": "2026-11-08T00:00:00Z",
          "start_date": "2026-11-06T00:00:00Z"
        }
      ],
      "rating": 4.5592656,
      "campsite_reserve_type": [
        "Site-Specific"
      ],
      "campsite_type_of_use": [
        "Overnight"
      ],
      "count_2": "99",
      "city": "Triangle",
      "country_code": "United States",
      "description": "Oak Ridge Campground is a 100-site, wooded campground located in Prince William Forest Park, 35 miles (56 km) southwest of Washington, DC. The park's land was set aside during the Great Depression, and in 1935 the Civilian Conservation Corps (CCC) began restoring the previously over-farmed acreage, converting it to recreational lands for public use. The CCC built trails, dams and cabins, making the park a wonderful place for recreation and relaxation. Large group camping is not permitted at Oak Ridge Campground. Please read the need to know section for additional information.Oak Ridge Campground is located in Prince William Forest Park, which preserves approximately 15,000 acres (6070 ha) including a major portion of the Quantico Creek watershed. The area is the largest example of a piedmont forest ecosystem, the piedmont being the geographic plateau between the Appalachian Mountains and the Atlantic coast. The park represents one of the largest parcels of undeveloped land in the area and is the National Park Service's third largest unit in Virginia.  Various geological outcroppings, winding creeks, gently rolling slopes and man-made lakes make wonderful destinations for any adventurous visitor.   The park is home to many  animals  including 46 species of mammals, 22 species of amphibians, 25 species of reptiles, more than 129 species of birds, 26 species of fish and an unknown number of invertebrates.  More than 900  plant  species exist in Prince William Forest Park, from the smallest wildflower to the tallest tree. From tree bark in winter, wildflowers in spring, canopy  [truncated]",
      "description_2": "<p><strong>GPS devices will sometimes try to take you on closed gravel service roads to the campground. The only vehicle entrance to the campground is through the main park entrance on VA 619/Joplin Road. Try using 18511 Joplin Road, Triangle, VA 22172 to get to the main park entrance and following signs in the park to the campground.</strong></p>\n\n<p>From Washington, D.C., and points north, take I-95 south to exit 150-B toward VA Route 619/Joplin Road. The park entrance is the second right. It is an additional 15-20 minute drive from the park entrance to Oak Ridge Campground. <br><br>From Fredericksburg, Virginia, and points south, take I-95 north to exit 150 toward VA Route 619/Joplin Road. Turn left at the bottom of the exit ramp and continue on VA Route 619 West approximately 1/4 mile to the park entrance. <br><br>Washington Dulles International Airport and Ronald Reagan Washington National Airport are approximately 45 minutes drive-time from Prince William Forest Park. Baltimore/Washington International Airport and Richmond International Airport are 90 minutes away. <br><br>There is no bus service near the park. Local commuter buses may be available near the park via the PRTC system. Amtrak and Virginia Railway Express services are available in nearby Quantico, Virginia, approximately 5 miles from the park entrance. There is no public transportation directly to the park.</p>\n",
      "price": "113.15",
      "id": "233379",
      "entity_type": "campground",
      "date_2": "2018-09-30T00:00:00Z",
      "has_lottery": false,
      "description_3": "Oak Ridge Campground is a 100-site, wooded campground located in Prince William Forest Park, 35 miles (56 km) southwest of Washington, DC. The park's land was set aside during the Great Depression, and in 1935 the Civilian Conservation Corps (CCC) began restoring the previously over-farmed acreage, converting it to recreational lands for public use. The CCC built trails, dams and cabins, making the park a wonderful place for recreation and relaxation. Large group camping is not permitted at Oak Ridge Campground. Please read the need to know section for additional information.Oak Ridge Campground is located in Prince William Forest Park, which preserves approximately 15,000 acres (6070 ha) including a major portion of the Quantico Creek watershed. The area is the largest example of a piedmont forest ecosystem, the piedmont being the geographic plateau between the Appalachian Mountains and the Atlantic coast. The park represents one of the largest parcels of undeveloped land in the area and is the National Park Service's third largest unit in Virginia.  Various geological outcroppings, winding creeks, gently rolling slopes and man-made lakes make wonderful destinations for any adventurous visitor.   The park is home to many  animals  including 46 species of mammals, 22 species of amphibians, 25 species of reptiles, more than 129 species of birds, 26 species of fish and an unknown number of invertebrates.  More than 900  plant  species exist in Prince William Forest Park, from the smallest wildflower to the tallest tree. From tree bark in winter, wildflowers in spring, canopy  [truncated]",
      "id_2": "233379_asset",
      "latitude": "38.60179900000000",
      "url": [
        {
          "description": "Virginia State Tourism",
          "link_type": "Other",
          "title": "Virginia State Tourism",
          "url": "http://www.virginia.org/"
        },
        {
          "description": "Virginia State Road Conditions",
          "link_type": "Other",
          "title": "Virginia State Road Conditions",
          "url": "http://www.virginiadot.org"
        }
      ],
      "longitude": "-77.41429900000000",
      "name": "OAK RIDGE CAMPGROUND",
      "description_4": [
        {
          "text": "<p><strong>You are responsible for complying with all laws, regulations and policies.</strong> In addition to the rules listed here, <a href=\"https://www.ecfr.gov/current/title-36\" rel=\"nofollow\">Title 36 of the Code of Federal Regulations</a> and the <a href=\"https://www.nps.gov/prwi/learn/management/park-superintendent-compendium-revised.htm\" rel=\"nofollow\">Superintendent's Compendium</a> apply. For further information or to ask questions, please contact the park's visitor center at 703-221-7181.</p>",
          "type": "warning"
        },
        {
          "text": "<p><strong>Entrance Fee. </strong>Prince William Forest Park charges an entrance fee separate from camping fees. You may pay the fee upon arrival at the entrance station or <a href=\"https://www.recreation.gov/sitepass/72420\" rel=\"nofollow\"><strong>purchase in advance.</strong></a> The park also honors valid <a href=\"https://www.nps.gov/planyourvisit/passes.htm#america-the-beautiful-passes\" rel=\"nofollow\"><strong>America the Beautiful-the National Parks and Federal Recreational Lands</strong></a> passes (also known as an interagency passes, e.g., Senior, 4th Grade, Military, etc.). Visit the park's <a href=\"https://www.nps.gov/prwi/planyourvisit/fees.htm\" rel=\"nofollow\">Fees & Passes</a> web page for more information. </p>",
          "type": "warning"
        },
        {
          "text": "<p><strong>Reservation Maximum. </strong>Campers may stay a maximum of 15 consecutive nights or 30 nights camping during a calendar year (January to December). Visitors can apply for a waiver for additional nights camping at the visitor center.</p>",
          "type": "warning"
        }
      ],
      "rating_2": 599,
      "url_2": null,
      "id_3": "128",
      "org_name": "National Park Service",
      "id_4": "2896",
      "parent_name": "Prince William Forest Park",
      "parent_type": "recarea",
      "url_3": "https://cdn.recreation.gov/public/2023/07/24/19/57/233379_e49808b1-3bc8-47e5-b882-3b171e114b40_700.webp",
      "reservable": true,
      "state_code": "Virginia",
      "time_zone": "America/New_York",
      "type": "STANDARD",
      "count_3": 6,
      "count_4": 1,
      "campsite_equipment_name": [
        "Tent",
        "RV",
        "Trailer"
      ],
      "campsite_max_vehicle_length": 32,
      "price_2": 26,
      "price_3": 26,
      "price_4": "night"
    },
    {
      "activities": [
        {
          "activity_description": "",
          "activity_fee_description": "",
          "activity_id": 0,
          "activity_name": "Biking"
        },
        {
          "activity_description": "",
          "activity_fee_description": "",
          "activity_id": 0,
          "activity_name": "Birding"
        },
        {
          "activity_description": "",
          "activity_fee_description": "",
          "activity_id": 0,
          "activity_name": "Backpacking"
        }
      ],
      "addresses": [
        {
          "address_type": "",
          "city": "TRIANGLE",
          "country_code": "",
          "postal_code": "22172",
          "state_code": "VA",
          "street_address1": "",
          "street_address2": "ATTN: CABIN CAMPS",
          "street_address3": "18100 PARK HEADQUARTERS RD"
        }
      ],
      "aggregate_cell_coverage": 2.7560975609756095,
      "availability": "available",
      "count": 4,
      "date": [
        {
          "end_date": "2026-11-08T00:00:00Z",
          "start_date": "2026-11-06T00:00:00Z"
        }
      ],
      "rating": 3.6862745,
      "campsite_reserve_type": [
        "Site-Specific"
      ],
      "campsite_type_of_use": [
        "Overnight"
      ],
      "count_2": "13",
      "city": "Triangle",
      "country_code": "United States",
      "description": "Cabin Camp 3 is located in Prince William Forest Park and is one of five large cabin camp facilities located in the park. Camp 3 is the only camp where visitors can rent a single cabin. There are thirteen cabins available for rent. The cabins are very rustic and provide a unique camping experience in Northern Virginia. The cabins offer easy access to 37 miles (60 km) of hiking and 21 miles (34 km) of biking trails in the park.  The park's land was set aside during the Great Depression, and in 1935 the Civilian Conservation Corps (CCC) began restoring the previously over-farmed acreage, converting it to recreational lands for public use. The CCC built trails, dams and cabins, making the park a wonderful place for recreation and relaxation.  Prince William Forest Park preserves approximately 15,000 acres (6070 ha) including a major portion of the Quantico Creek watershed. The area is the largest example of a piedmont forest ecosystem, the piedmont being the geographic plateau between the Appalachian Mountains and the Atlantic coast. The park represents one of the largest parcels of undeveloped land in the area and is the National Park Service's third largest unit in Virginia.   Various geological outcroppings, winding creeks, gently rolling slopes and man-made lakes make wonderful destinations for any adventurous visitor.    The park is home to many  animals  including 46 species of mammals, 22 species of amphibians, 25 species of reptiles, more than 129 species of birds, 26 species of fish and an unknown number of invertebrates.  More than 900  plant  species exist in Prince [truncated]",
      "description_2": "<p>From Washington, D.C., and points north, take I-95 south to exit 150-B toward VA Route 619/Joplin Road. The park entrance is the second right. Cabin Camp 3 is 2 miles from the park entrance along Scenic Drive. </p>\n<p>From Fredericksburg, Virginia, and points south, take I-95 north to exit 150 toward VA Route 619/Joplin Road. Turn left at the bottom of the exit ramp and continue on VA Route 619 West approximately 1/4 mile to the park entrance.  </p>\n<p>Washington Dulles International Airport and Ronald Reagan Washington National Airport are approximately 45 minutes drive-time from Prince William Forest Park. Baltimore/Washington International Airport and Richmond International Airport are 90 minutes away.  </p>\n<p>There is no bus service near the park. Local commuter buses may be available near the park via the PRTC system. Amtrak and Virginia Railway Express services are available in nearby Quantico, Virginia, approximately 5 miles from the park entrance. There is no public transportation directly to the park.</p>\n",
      "price": "114.88",
      "id": "10007130",
      "entity_type": "campground",
      "date_2": "2019-09-03T20:01:52.932Z",
      "has_lottery": false,
      "description_3": "Cabin Camp 3 is located in Prince William Forest Park and is one of five large cabin camp facilities located in the park. Camp 3 is the only camp where visitors can rent a single cabin. There are thirteen cabins available for rent. The cabins are very rustic and provide a unique camping experience in Northern Virginia. The cabins offer easy access to 37 miles (60 km) of hiking and 21 miles (34 km) of biking trails in the park.  The park's land was set aside during the Great Depression, and in 1935 the Civilian Conservation Corps (CCC) began restoring the previously over-farmed acreage, converting it to recreational lands for public use. The CCC built trails, dams and cabins, making the park a wonderful place for recreation and relaxation.  Prince William Forest Park preserves approximately 15,000 acres (6070 ha) including a major portion of the Quantico Creek watershed. The area is the largest example of a piedmont forest ecosystem, the piedmont being the geographic plateau between the Appalachian Mountains and the Atlantic coast. The park represents one of the largest parcels of undeveloped land in the area and is the National Park Service's third largest unit in Virginia.   Various geological outcroppings, winding creeks, gently rolling slopes and man-made lakes make wonderful destinations for any adventurous visitor.    The park is home to many  animals  including 46 species of mammals, 22 species of amphibians, 25 species of reptiles, more than 129 species of birds, 26 species of fish and an unknown number of invertebrates.  More than 900  plant  species exist in Prince [truncated]",
      "id_2": "10007130_asset",
      "latitude": "38.56355907351039",
      "url": [
        {
          "description": "Camp 3 map",
          "link_type": "",
          "title": "Camp 3 map",
          "url": "https://www.nps.gov/prwi/planyourvisit/cabin-camp-3-group-map.htm"
        }
      ],
      "longitude": "-77.36013815579147",
      "name": "Cabin Camp 3",
      "description_4": [
        {
          "text": "<p><strong>A maximum of 2 vehicles per reservation. THESE ARE WALK IN CABINS </strong>Parking is limited in the main parking lot area. Vehicles are parked in a central parking lot. Campers must walk to the cabins from between 550 feet/152 m (A Unit) and 900 feet/274 m (B Unit). Wheeled carts may be available to help with personal items. These cabins are historic and very rustic. They contain metal cots with a vinyl coated mattress, a closet, a ceiling fan with a light, and windows with screens and shutters. The cabins are not locked, so you do not need keys.</p>",
          "type": "warning"
        },
        {
          "text": "<p><strong>Check in time is 3:00 p.m. and check out time is noon.</strong></p>",
          "type": "warning"
        },
        {
          "text": "<p><strong>Entrance Fee. </strong>Prince William Forest Park charges an entrance fee separate from cabin fees. You may pay the fee upon arrival at the entrance station or <a href=\"https://www.recreation.gov/sitepass/72420\" rel=\"nofollow\"><strong>purchase in advance.</strong></a> The park also honors valid <a href=\"https://www.nps.gov/planyourvisit/passes.htm#america-the-beautiful-passes\" rel=\"nofollow\"><strong>America the Beautiful-the National Parks and Federal Recreational Lands</strong></a> passes (also known as an interagency passes, e.g., Senior, 4th Grade, Military, etc.). Visit the park's <a href=\"https://www.nps.gov/prwi/planyourvisit/fees.htm\" rel=\"nofollow\">Fees & Passes</a> web page. </p>",
          "type": "warning"
        }
      ],
      "rating_2": 51,
      "url_2": null,
      "id_3": "128",
      "org_name": "National Park Service",
      "id_4": "2896",
      "parent_name": "Prince William Forest Park",
      "parent_type": "recarea",
      "url_3": "https://cdn.recreation.gov/public/2019/10/09/19/39/10007130_ef047c58-0a8f-425d-b7ac-61a3d43086a8_700.webp",
      "reservable": true,
      "state_code": "Virginia",
      "time_zone": "America/New_York",
      "type": "STANDARD",
      "count_3": null,
      "count_4": null,
      "campsite_equipment_name": [
        "Hammock"
      ],
      "campsite_max_vehicle_length": null,
      "price_2": 70,
      "price_3": 50,
      "price_4": "night"
    }
  ],
  "ok": true
}
```

## www.thumbtack.com

Task: Go to https://www.thumbtack.com/ and find electricians near 10203.

Hand check: **no** — Typing electricians did not yield an identifiable result to click. The only SDK function replays the homepage; no electrician results near 10203 were recorded.

Collection: navigate: https://www.thumbtack.com/; search: https://www.thumbtack.com/; click: No identifiable search result link

SDK signatures:
```python
other_e_5e3812603705() -> list[Row_e_5e3812603705]
```

Search/suggestion/detail replay rows (first three; long strings shortened, HTML shown as text):

No generated search or suggestion endpoint; any available recorded detail call is assessed separately above.

## www.accuweather.com

Task: Go to https://www.accuweather.com/ and Show daily weather for New York City.

Hand check: **yes** — There is no emitted search endpoint, but the recorded result-detail SDK contains New York's 10-Day Weather Forecast: 11/3 69/56 F partly sunny, 11/4 71/59 F morning fog then partly sunny, 11/5 68/62 F afternoon showers, and seven further days. Thus the captured detail call answers the daily-weather task. Values describe the recording, not current weather.

Collection: navigate: https://www.accuweather.com/; search: https://www.accuweather.com/; click: https://www.accuweather.com/en/us/new-york/10021/weather-forecast/349727?type=locality

SDK signatures:
```python
other_e_017125708f5c() -> list[Row_e_017125708f5c]
detail_e_12a152b84387(path_4: int, path_6: int, type: str) -> list[Row_e_12a152b84387]
```

Search/suggestion/detail replay rows (first three; long strings shortened, HTML shown as text):

```json
{
  "id": "e_12a152b84387",
  "function": "detail_e_12a152b84387",
  "semantics": "detail",
  "template": "/en/us/new-york/{path_4}/weather-forecast/{path_6}?type={type}",
  "arguments": [
    10021,
    349727,
    "locality"
  ],
  "row_count": 1,
  "rows": [
    {
      "value": "emperature Hourly Weather Chevron left 1 PM 66° 0% 2 PM 68° 0% 3 PM 69° 0% 4 PM 68° 0% 5 PM 66° 0% 6 PM 64° 0% 7 PM 61° 0% 8 PM 61° 0% 9 PM 60° 0% 10 PM 60° 0% 11 PM 60° 0% 12 AM 59° 0% Chevron right 10-Day Weather Forecast Today 11/3 69° 56° Partly sunny Night: Mainly clear; fog late 0% Wed 11/4 71° 59° Fog in the a.m.; partly sunny Mostly cloudy 5% Thu 11/5 68° 62° A few afternoon showers Cloudy, showers around; warm 60% Fri 11/6 67° 57° Rain Rain tapering off 98% Sat 11/7 65° 49° Partly sunny and less humid Clear 11% Sun 11/8 61° 49° Mostly sunny Clear to partly cloudy 13% Mon 11/9 56° 46° Mostly cloudy, a little rain Partly cloudy 56% Tue 11/10 55° 47° Sunny Mainly clear 1% Wed 11/11 56° 45° Partly sunny Partly cloudy 5% Thu 11/12 54° 43° Clouds and sunshine Clear 1% Sun & Moon 10 hrs 22 mins Rise 6:28 AM Set 4:50 PM Waning Crescent Rise 12:26 AM Set 2:03 PM Air Quality See More Air Quality Poor The air has reached a high level of pollution and is unhealthy for sensitive groups. Reduce time spent outside if you are feeling symptoms such as difficulty breathing or throat irritation. Allergy Outlook See All Tree Pollen Low Data is not supported in this location Ragweed Pollen Low Data is not supported in this location Mold Moderate Data is not supported in this location Grass Pollen Low Data is not supported in this location Dust & Dander High Data is not supported in this location Top Stories Severe Weather Severe storms threaten Plains, Election Day plans 4 hours ago Weather News Flooding forces Election Day voting changes in Florida and Southwest 27 minutes ago Weather [truncated]"
    }
  ],
  "ok": true
}
```

## www.healthgrades.com

Task: Go to https://www.healthgrades.com/ and Browse optometrists who offer telehealth services in Columbus, OH.

Hand check: **no** — The autosuggest SDK returns Optometry and specialty categories. It does not provide provider rows constrained to Columbus, OH and telehealth.

Collection: navigate: https://www.healthgrades.com/; search: https://www.healthgrades.com/usearch?entityCode=PS609&searchType=PracticingSpecialty&what=Optometrists&pt=38.0302%2C-78.4769&state=VA&where=Charlottesville%2C%20VA; click: https://www.healthgrades.com/optometry-directory/va-virginia/vienna

SDK signatures:
```python
suggest_e_bb528ca1fa57(hl: bool, pt: str, term: str) -> list[Row_e_bb528ca1fa57]
```

Search/suggestion/detail replay rows (first three; long strings shortened, HTML shown as text):

```json
{
  "id": "e_bb528ca1fa57",
  "function": "suggest_e_bb528ca1fa57",
  "semantics": "suggest",
  "template": "/api/autosuggest/what?hl={hl}&pt={pt}&term={term}",
  "arguments": [
    true,
    "38.0302,-78.4769",
    "optometrists"
  ],
  "row_count": 3,
  "rows": [
    {
      "title": "Healthcare Specialty",
      "category": "Specialty",
      "catType": "ProviderPracticingSpecialty",
      "id": 8,
      "suggestions": [
        {
          "content": {
            "hasContent": false,
            "contentUrl": "/autosuggest/pracspec/ps609"
          },
          "entity": {
            "practicingSpecialtyCode": "PS609",
            "practicingSpecialtyRollupCodes": [
              "PS609"
            ],
            "specialtyLegacyId": 101,
            "isRollup": true,
            "nameInfo": {
              "name": "Optometry",
              "nameIst": "Optometrist",
              "nameIsts": "Optometrists"
            },
            "entityType": 8,
            "type": "Specialty",
            "clinicalFocus": []
          },
          "highlightedText": "<em>Optometrists</em>",
          "value": "Optometrists",
          "isFriendsAndFamily": false
        },
        {
          "content": {
            "hasContent": false,
            "contentUrl": "/autosuggest/pracspec/ps714"
          },
          "entity": {
            "practicingSpecialtyCode": "PS714",
            "practicingSpecialtyRollupCodes": [
              "PS714"
            ],
            "specialtyLegacyId": 980,
            "isRollup": true,
            "nameInfo": {
              "name": "Pediatric Optometry",
              "nameIst": "Pediatric Optometrist",
              "nameIsts": "Pediatric Optometrists"
            },
            "entityType": 8,
            "type": "Specialty",
            "clinicalFocus": []
          },
          "highlightedText": "Pediatric <em>Optometrists</em>",
          "value": "Pediatric Optometrists",
          "isFriendsAndFamily": false
        },
        {
          "content": {
            "hasContent": false,
            "contentUrl": "/autosuggest/pracspec/ps587"
          },
          "entity": {
            "practicingSpecialtyCode": "PS587",
            "practicingSpecialtyRollupCodes": [
              "PS609"
            ],
            "specialtyLegacyId": 101,
            "isRollup": false,
            "nameInfo": {
              "name": "Occupational Optometry",
              "nameIst": "Occupational Optometrist",
              "nameIsts": "Occupational Optometrists"
            },
            "entityType": 8,
            "type": "Specialty",
            "clinicalFocus": []
          },
          "highlightedText": "Occupational <em>Optometrists</em>",
          "value": "Occupational Optometrists",
          "isFriendsAndFamily": false
        }
      ],
      "searchType": "PracticingSpeciality"
    },
    {
      "title": "Group Practices Near {Location}",
      "category": "Practice",
      "catType": "ProviderPractice",
      "id": 128,
      "suggestions": [
        {
          "content": {
            "hasContent": false
          },
          "entity": {
            "practiceId": "HGPPZ4c36515544540000",
            "profileUrl": "/group-directory/va-virginia/reston/eye-institute-of-reston-optometrists-x84mgm",
            "type": "Practice"
          },
          "highlightedText": "<span class='name'>Eye Institute of Reston, <em>Optometrists</em></span>, <span class='location'>Reston, VA</span>",
          "value": "Eye Institute of Reston, Optometrists"
        },
        {
          "content": {
            "hasContent": false
          },
          "entity": {
            "practiceId": "HGPPZ474d515558370000",
            "profileUrl": "/group-directory/md-maryland/pasadena/woolf-and-woolf-optometrists-xx4rw7",
            "type": "Practice"
          },
          "highlightedText": "<span class='name'>Woolf and Woolf <em>Optometrists</em></span>, <span class='location'>Pasadena, MD</span>",
          "value": "Woolf and Woolf Optometrists"
        },
        {
          "content": {
            "hasContent": false
          },
          "entity": {
            "practiceId": "HGPPZ4a4751554b590000",
            "profileUrl": "/group-directory/pa-pennsylvania/pittsburgh/john-hughes-associates-optometrists-x842wh",
            "type": "Practice"
          },
          "highlightedText": "<span class='name'>John Hughes Associates <em>Optometrists</em></span>, <span class='location'>Pittsburgh, PA</span>",
          "value": "John Hughes Associates Optometrists"
        }
      ],
      "searchType": null
    },
    {
      "title": "Health Content",
      "category": "UcmsContent",
      "catType": "UcmsContent",
      "id": 33554432,
      "suggestions": [
        {
          "content": {
            "hasContent": true,
            "contentUrl": "https://resources.healthgrades.com/right-care/eye-health/my-dry-eye-journey-connecting-with-my-optometrist?referrerSource=autosuggest"
          },
          "entity": {
            "id": "https://resources.healthgrades.com/right-care/eye-health/my-dry-eye-journey-connecting-with-my-optometrist?referrerSource=autosuggest",
            "name": "My Dry Eye Journey: Connecting With My Optometrist",
            "entityType": 33554432,
            "type": "UcmsContent"
          },
          "highlightedText": "My Dry Eye Journey: Connecting With My Optometrist",
          "value": "My Dry Eye Journey: Connecting With My Optometrist"
        },
        {
          "content": {
            "hasContent": true,
            "contentUrl": "https://resources.healthgrades.com/right-care/eye-health/6-tips-for-choosing-an-optometrist?referrerSource=autosuggest"
          },
          "entity": {
            "id": "https://resources.healthgrades.com/right-care/eye-health/6-tips-for-choosing-an-optometrist?referrerSource=autosuggest",
            "name": "6 Tips for Choosing an Optometrist",
            "entityType": 33554432,
            "type": "UcmsContent"
          },
          "highlightedText": "6 Tips for Choosing an Optometrist",
          "value": "6 Tips for Choosing an Optometrist"
        },
        {
          "content": {
            "hasContent": true,
            "contentUrl": "https://resources.healthgrades.com/right-care/eye-health/optometrist-your-vision-care-specialist?referrerSource=autosuggest"
          },
          "entity": {
            "id": "https://resources.healthgrades.com/right-care/eye-health/optometrist-your-vision-care-specialist?referrerSource=autosuggest",
            "name": "Optometrist: Your Vision Care Specialist",
            "entityType": 33554432,
            "type": "UcmsContent"
          },
          "highlightedText": "Optometrist: Your Vision Care Specialist",
          "value": "Optometrist: Your Vision Care Specialist"
        }
      ],
      "searchType": null
    }
  ],
  "ok": true
}
```

## www.bestbuy.com

Task: Go to https://www.bestbuy.com/ and Browse 8K Samsung TVs that are open box.

Hand check: **no** — The Samsung search opens a Galaxy Tab tablet. GraphQL query SDKs replay product, review and image data, but do not establish the intersection of 8K, Samsung TVs and open-box inventory. One recorded GraphQL error-only endpoint is excluded.

Collection: navigate: https://www.bestbuy.com/; search: https://www.bestbuy.com/site/searchpage.jsp?id=pcat17071&st=Samsung; click: https://www.bestbuy.com/product/samsung-galaxy-tab-s12-ultra-14-6-256gb-wi-fi-7-with-s-pen-gray/JJGRF3V39C/sku/6688292

SDK signatures:
```python
other_e_5b6914272d6e() -> list[Row_e_5b6914272d6e]
other_e_60d874683c6b(deviceClass: str, locale: str) -> list[Row_e_60d874683c6b]
other_e_75fc9f5c5d51(deviceClass: str, isBot: bool, surveyId: str) -> list[Row_e_75fc9f5c5d51]
suggest_e_9d79e53aae89(skuids: str) -> list[Row_e_9d79e53aae89]
list_e_b911b20c568c(skuId: str, pageNumber: int, pageSize: int) -> list[Row_e_b911b20c568c]
detail_e_d2001fb2df9a(skuIds: list) -> list[Row_e_d2001fb2df9a]
detail_e_f7b25f3fa8c7(abtest353ScalingStrategy: str, abtest353Variant: str, deviceClass: str, displayLocation: str, pageName: str, skuId: int) -> list[Row_e_f7b25f3fa8c7]
detail_e_fe641c591668(skuId: str, includeDimensions: bool, includeSpecifications: bool) -> list[Row_e_fe641c591668]
```

Search/suggestion/detail replay rows (first three; long strings shortened, HTML shown as text):

```json
{
  "id": "e_9d79e53aae89",
  "function": "suggest_e_9d79e53aae89",
  "semantics": "suggest",
  "template": "/suggest/v1/fragment/products/www?skuids={skuids}",
  "arguments": [
    "6671590,6671593,6670835,6671584,6670833,6670829,6671587,6670834,6671516"
  ],
  "row_count": 9,
  "rows": [
    {
      "url": "/product/samsung-55-class-m70h-series-mini-led-4k-uhd-samsungvision-ai-smart-tizen-tv-2026/JJGRF3QGP2",
      "imageUrl": "BestBuy_US/images/products/cf9e50d1-7768-4d4b-adbc-ec64e27ed431.jpg",
      "description": "Samsung - 55\" Class M70H Series Mini LED 4K UHD SamsungVision AI Smart Tizen TV (2026) - Front_Zoom",
      "title": "Samsung - 55\" Class M70H Series Mini LED 4K UHD SamsungVision AI Smart Tizen TV (2026)",
      "id": "6671590",
      "rating": "4.7",
      "rating_2": "185"
    },
    {
      "url": "/product/samsung-75-class-m70h-series-mini-led-4k-uhd-samsungvision-ai-smart-tizen-tv-2026/JJGRF3QGSY",
      "imageUrl": "BestBuy_US/images/products/1c848cfe-e6bb-4a9d-8728-293b63594f7e.jpg",
      "description": "Samsung - 75\" Class M70H Series Mini LED 4K UHD SamsungVision AI Smart Tizen TV (2026) - Front_Zoom",
      "title": "Samsung - 75\" Class M70H Series Mini LED 4K UHD SamsungVision AI Smart Tizen TV (2026)",
      "id": "6671593",
      "rating": "4.8",
      "rating_2": "91"
    },
    {
      "url": "/product/samsung-65-class-u8000h-series-crystal-uhd-4k-smart-tizen-tv-2026/JJGRF3QTGR",
      "imageUrl": "BestBuy_US/images/products/aa8a5020-a545-4d94-8c6a-603453def643.jpg",
      "description": "Samsung - 65” Class U8000H Series Crystal UHD 4K Smart Tizen TV (2026) - Front_Zoom",
      "title": "Samsung - 65” Class U8000H Series Crystal UHD 4K Smart Tizen TV (2026)",
      "id": "6670835",
      "rating": "4.8",
      "rating_2": "126"
    }
  ],
  "ok": true
}
```

```json
{
  "id": "e_d2001fb2df9a",
  "function": "detail_e_d2001fb2df9a",
  "semantics": "detail",
  "template": "/gateway/graphql",
  "arguments": [
    [
      "6548823",
      "6453902"
    ]
  ],
  "row_count": 2,
  "rows": [
    {
      "id": "6548823",
      "brand": "Norton",
      "whatItIs": [
        "Antivirus and Internet Security Software",
        "Free Trial",
        "Norton Antivirus"
      ],
      "title": "Norton - 360 (3 Device) with LifeLock Identity Advisor (1 Adult) Internet Security + Scam Protection + VPN (6 Month Subscription) - Android, Apple iOS, Mac OS, Windows [Digital]",
      "name___typename": "ProductName",
      "description": "Norton 360 Deluxe for 3 devices is the all-in-one choice to help keep yourself and your loved ones safe from hidden scams, phishing, malware, and viruses, plus a VPN to help keep internet browsing private, as well as cloud backup for Windows PCs to keep your files safer, and parental controls. With our Advanced AI scam protection you can stop wondering if a message or email is suspicious. Help protect your private and financial information when you post, bank, and shop online. LifeLock Identity Advisor offers US-based Identity Restoration Specialists to help you each step of the way, should you discover you’re a victim of identity theft.",
      "description___typename": "ProductDescription",
      "primaryImage": {
        "piscesHref": "https://pisces.bbystatic.com/image2/BestBuy_US/images/products/4f54d917-5f18-4f3c-8f83-129210582029.png",
        "__typename": "ProductImage"
      },
      "field__typename": "Product",
      "openBoxCondition": null
    },
    {
      "id": "6453902",
      "brand": "YouTube",
      "whatItIs": [
        "Specialty Service",
        "Youtube Premium",
        "Youtube Video"
      ],
      "title": "Free YouTube Premium for 3 months (new subscribers only)",
      "name___typename": "ProductName",
      "description": "Auto-renews at $15.99/mo. YouTube Premium is everything you love about YouTube – ad-free and uninterrupted. Watch YouTube without ads, then download your favorites to view them on-the-go. Multi-tasking? Don’t worry, mobile videos and music play seamlessly when your screen is off. Oh, and you also get premium access to our music streaming app – YouTube Music.",
      "description___typename": "ProductDescription",
      "primaryImage": null,
      "field__typename": "Product",
      "openBoxCondition": null
    }
  ],
  "ok": true
}
```

```json
{
  "id": "e_f7b25f3fa8c7",
  "function": "detail_e_f7b25f3fa8c7",
  "semantics": "detail",
  "template": "/site/canopy/component/shop/package-deals-carousel/v1?abtest353ScalingStrategy={abtest353ScalingStrategy}&abtest353Variant={abtest353Variant}&deviceClass={deviceClass}&displayLocation={displayLocation}&pageName={pageName}&skuId={skuId}",
  "arguments": [
    "undefined",
    "undefined",
    "l",
    "Product Detail Page",
    "Product Detail Page",
    6688292
  ],
  "row_count": 1,
  "rows": [
    {
      "value": "\n                            \n                         <div style=\"display: none;\" data-shop-package-deals-carousel-v1=\"no-content\" >No content</div>"
    }
  ],
  "ok": true
}
```

```json
{
  "id": "e_fe641c591668",
  "function": "detail_e_fe641c591668",
  "semantics": "detail",
  "template": "/gateway/graphql",
  "arguments": [
    "6688292",
    false,
    false
  ],
  "row_count": 28,
  "rows": [
    {
      "url": "https://pisces.bbystatic.com/image2/BestBuy_US/images/products/94ca4cc6-aded-43b0-b939-561d966388c5.jpg",
      "rel": "Front_Zoom",
      "supportsOverlayDimensions": null,
      "description": "Front. Samsung - Galaxy Tab S12 Ultra - 14.6\" 256GB - Wi-Fi 7 - with S-Pen - Gray.",
      "field__typename": "ProductImage"
    },
    {
      "url": "https://pisces.bbystatic.com/prescaled/500/500/image2/BestBuy_US/images/products/94ca4cc6-aded-43b0-b939-561d966388c5.jpg",
      "rel": "Front_Standard",
      "supportsOverlayDimensions": null,
      "description": "Front. Samsung - Galaxy Tab S12 Ultra - 14.6\" 256GB - Wi-Fi 7 - with S-Pen - Gray.",
      "field__typename": "ProductImage"
    },
    {
      "url": "https://pisces.bbystatic.com/prescaled/105/210/image2/BestBuy_US/images/products/94ca4cc6-aded-43b0-b939-561d966388c5.jpg",
      "rel": "Front_Detail",
      "supportsOverlayDimensions": null,
      "description": "Front. Samsung - Galaxy Tab S12 Ultra - 14.6\" 256GB - Wi-Fi 7 - with S-Pen - Gray.",
      "field__typename": "ProductImage"
    }
  ],
  "ok": true
}
```
