import json
rows = []
args = json.loads('[{"searchFormAnswers": [], "keywordPk": "102906937284094959", "zipCode": "10203", "projectPk": null, "supportedSections": ["PRO_GROUP", "MARKET_AVERAGES", "PRICE_HIDING_UPSELL", "HEADER", "ERROR", "NO_MORE_PROS", "CATEGORY_NOT_SUPPORTED", "PROJECT_PRICING", "GUARANTEE", "PRO_CURATION", "NEAR_MATCH_PROS", "INVALID_ZIP_CODE", "QUICK_CONNECT"], "supportedIntroTypes": ["CONTACT", "FULFILLMENT", "CALL", "AVAILABILITY", "ESTIMATION", "INSTANT_BOOK_UPSELL", "CONNECT_TO_BOOK"], "searchBarQueryPk": "594583553105223681", "userQueryPk": "594583572254040065", "isNearMePage": false, "sourcePage": "FILTER_VIEW", "sourceEvent": "INITIAL_LOAD", "proListReferrer": "HOME_PAGE_SEARCH", "isFromImproveSpMismatch": false}]')
rows.append(site.list_pro_response(args[0]))
done(json.dumps(rows))
