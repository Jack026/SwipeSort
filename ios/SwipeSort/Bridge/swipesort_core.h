#ifndef SWIPESORT_CORE_H
#define SWIPESORT_CORE_H

#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct Deck Deck;

Deck *ss_deck_new(void);
void ss_deck_free(Deck *deck);
void ss_string_free(char *ptr);

void ss_deck_load(Deck *deck, const char *data);
char *ss_deck_save(const Deck *deck);

void ss_deck_clear_items(Deck *deck);
void ss_deck_push_item(
    Deck *deck,
    const char *uri,
    const char *name,
    bool video,
    int64_t size,
    int64_t added,
    int64_t modified,
    int64_t duration,
    bool trash
);
void ss_deck_rebuild(Deck *deck);
void ss_deck_reconcile(Deck *deck);

/// screen: 0 = Deck, 1 = Review, 2 = Bin
void ss_deck_switch_screen(Deck *deck, uint8_t screen);
/// filter: 0 = All, 1 = Photos, 2 = Videos
void ss_deck_set_filter(Deck *deck, uint8_t filter);
void ss_deck_step_pos(Deck *deck, int32_t delta);

/// choice: 0 = Keep, 1 = Queue
bool ss_deck_decide(Deck *deck, uint8_t choice);
void ss_deck_undo(Deck *deck);
void ss_deck_unqueue(Deck *deck);
void ss_deck_reset_kept(Deck *deck);
void ss_deck_remove_uri(Deck *deck, const char *uri);

char *ss_deck_snapshot_json(const Deck *deck);
char *ss_deck_planned_json(const Deck *deck);
bool ss_deck_validate_keys(const Deck *deck, const char *expected_keys_nl);

/// Returns -1 for none, 0 for Keep, 1 for Queue
int8_t ss_swipe_choice(float x, float y, float width);
char *ss_format_size(int64_t bytes);

#ifdef __cplusplus
}
#endif

#endif /* SWIPESORT_CORE_H */
