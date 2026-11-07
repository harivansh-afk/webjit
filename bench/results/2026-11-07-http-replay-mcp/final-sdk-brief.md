latest_topics(ascending: bool, order: str) -> list[LatestTopicsRow]
List latest from GET /latest.json?ascending={ascending}&order={order}.
ascending: other (query ascending); example 'false'
order: other (query order); example 'created'
Returns LatestTopicsRow rows:
  fancy_title (str | None; raw fancy_title): 'Déplacer une catégorie entre deux forums Discourse'
  fancy_title_localized (bool | None; raw fancy_title_localized): False
  locale (None | str; raw locale): None
  id (int | None; raw id): 416798
  title (str | None; raw title): 'Déplacer une catégorie entre deux forums Discourse'
  slug (str | None; raw slug): 'deplacer-une-categorie-entre-deux-forums-discourse'
  posts_count (int | None; raw posts_count): 2
  reply_count (int | None; raw reply_count): 0
  highest_post_number (int | None; raw highest_post_number): 2
  image_url (None | str; raw image_url): None
  created_at (str | None; raw created_at): '2026-11-07T07:26:19.866Z'
  last_posted_at (str | None; raw last_posted_at): '2026-11-07T07:30:10.160Z'
  bumped (bool | None; raw bumped): True
  bumped_at (str | None; raw bumped_at): '2026-11-07T07:30:10.160Z'
  archetype (str | None; raw archetype): 'regular'
  unseen (bool | None; raw unseen): False
  pinned (bool | None; raw pinned): False
  unpinned (None; raw unpinned): None
  excerpt (str | None; raw excerpt): 'Bonjour, \nJe suis admin de deux forums Discourse, mais j’ai peu de connaissances techniques. Est-il possible de reporter tout le contenu d’une catégorie d’un forum Discourse vers un autre ? \nMerci beaucoup.'
  visible (bool | None; raw visible): True
  closed (bool | None; raw closed): False
  archived (bool | None; raw archived): False
  bookmarked (None; raw bookmarked): None
  liked (None; raw liked): None
  thumbnails (object | None; raw thumbnails): None
  tags (list | None; raw tags): []
  tags_descriptions_spam (str | None; raw tags_descriptions.spam): None
  tags_descriptions_badges (str | None; raw tags_descriptions.badges): None
  tags_descriptions_how_to (str | None; raw tags_descriptions.how-to): None
  tags_descriptions_captcha (str | None; raw tags_descriptions.captcha): None
  tags_descriptions_live (str | None; raw tags_descriptions.live): None
  views (int | None; raw views): 7
  like_count (int | None; raw like_count): 0
  has_summary (bool | None; raw has_summary): False
  last_poster_username (str | None; raw last_poster_username): 'NateDhaliwal'
  category_id (int | None; raw category_id): 106
  op_like_count (int | None; raw op_like_count): 0
  pinned_globally (bool | None; raw pinned_globally): False
  featured_link (None; raw featured_link): None
  has_accepted_answer (bool | None; raw has_accepted_answer): False
  can_vote (bool | None; raw can_vote): False
  posters (list | None; raw posters): [{'extras': None, 'description': 'Original Poster', 'user_id': 196344, 'primary_group_id': None, 'flair_group_id': None}, {'extras': 'latest', 'description': 'Most Recent Poster', 'user_id': 135392, 'primary_group_id': None, 'flair_group_id': 48}]
  vote_count (int | None; raw vote_count): None
  user_voted (None; raw user_voted): None
Observed UI action: ['{"index": 2, "kind": "fetch", "mark_ms": 3399, "target": "https://meta.discourse.org/latest.json?order=created&ascending=false"}']

list_hot() -> list[ListHotRow]
List hot from GET /hot.json.
Returns ListHotRow rows:
  id (int | None; raw id): 115923
  username (str | None; raw username): 'Discourse'
  name (None | str; raw name): None
  avatar_template (str | None; raw avatar_template): '/user_avatar/meta.discourse.org/discourse/{size}/580155_2.png'
  admin (bool | None; raw admin): True
  trust_level (int | None; raw trust_level): 4
  moderator (bool | None; raw moderator): None
  flair_name (str | None; raw flair_name): None
  flair_url (str | None; raw flair_url): None
  flair_color (str | None; raw flair_color): None
  flair_group_id (int | None; raw flair_group_id): None
  primary_group_name (str | None; raw primary_group_name): None
  flair_bg_color (str | None; raw flair_bg_color): None
Observed UI action: ['{"index": 1, "kind": "navigate", "mark_ms": 218, "target": "https://meta.discourse.org/latest?order=created"}', '{"index": 3, "kind": "navigate", "mark_ms": 4860, "target": "https://meta.discourse.org/latest?order=created"}']

list_manifest_webmanifest() -> list[ListManifestWebmanifestRow]
List manifest webmanifest from GET /manifest.webmanifest.
Returns ListManifestWebmanifestRow rows:
  src (str | None; raw src): 'https://global.discourse-cdn.com/meta/optimized/3X/e/c/ecc92a52ee7353e03d5c0d1ea6521ce4541d9c25_2_512x512.png'
  sizes (str | None; raw sizes): '512x512'
  type (str | None; raw type): 'image/png'
  purpose (str | None; raw purpose): None
Observed UI action: ['{"index": 1, "kind": "navigate", "mark_ms": 218, "target": "https://meta.discourse.org/latest?order=created"}', '{"index": 3, "kind": "navigate", "mark_ms": 4860, "target": "https://meta.discourse.org/latest?order=created"}']

detail_latest(order: str) -> list[DetailLatestRow]
Detail latest from GET /latest?order={order}.
order: other (query order); example 'created'
Returns DetailLatestRow rows:
  title (str | None; raw title): 'Discourse Meta'
  headings (list | None; raw headings): []
  links (list | None; raw links): []
  tables (list | None; raw tables): []
  text_blocks (list | None; raw text_blocks): []
Observed UI action: ['{"index": 1, "kind": "navigate", "mark_ms": 218, "target": "https://meta.discourse.org/latest?order=created"}', '{"index": 3, "kind": "navigate", "mark_ms": 4860, "target": "https://meta.discourse.org/latest?order=created"}']

list_leaderboard(user_limit: int) -> list[ListLeaderboardRow]
List leaderboard from GET /leaderboard?user_limit={user_limit}.
user_limit: other (query user_limit); example '8'
Returns ListLeaderboardRow rows:
  id (int | None; raw id): 15900
  username (str | None; raw username): 'dax'
  name (str | None; raw name): 'Daniela'
  avatar_template (str | None; raw avatar_template): '/user_avatar/meta.discourse.org/dax/{size}/244677_2.png'
  total_score (int | None; raw total_score): 354
  position (int | None; raw position): 1
Observed UI action: ['{"index": 1, "kind": "navigate", "mark_ms": 218, "target": "https://meta.discourse.org/latest?order=created"}', '{"index": 3, "kind": "navigate", "mark_ms": 4860, "target": "https://meta.discourse.org/latest?order=created"}']