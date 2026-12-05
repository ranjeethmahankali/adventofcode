#include "util.h"

#include <assert.h>
#include <ctype.h>
#include <limits.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

// ========== Status ==========

int stat_printf(Status const s)
{
  switch (s) {
  case OK:
    return printf("[OK]");
  case ALLOC_FAILED:
    return printf("[ERROR] Failed to allocate memory");
  case OUT_OF_BOUNDS:
    return printf("[ERROR] Index is out of bounds");
  default:  // Weird.
    return -1;
  }
}

// ========== Array ==========

void *_arr_grow(void *ptr, size_t elemsize)
{
  _ArrHeader *h = _arr_header(ptr);
  if (h == NULL) {
    h = malloc(sizeof *h + elemsize);
    if (h == NULL)
      return NULL;
    h->count    = 0;
    h->capacity = 1;
    ptr         = h + 1;
  }
  else if (h->count == h->capacity) {
    size_t const newcap = h->capacity * 2;
    h                   = realloc(h, sizeof *h + newcap * elemsize);
    if (h == NULL)
      return NULL;
    h->capacity = newcap;
    ptr         = h + 1;
  }
  REQUIRE_WITH_MSG(h->count <= h->capacity, "Count cannot exceed capacity");
  return ptr;
}

void *_arr_grow_capacity(void *ptr, size_t const elemsize, size_t const nelems)
{
  // Handle the special case where ptr is NULL and nelems is 0
  // No allocation needed, just return the NULL ptr
  if (ptr == NULL && nelems == 0) {
    return ptr;  // Return NULL, which is valid for an empty array
  }
  _ArrHeader *h = _arr_header(ptr);
  if (h == NULL) {
    h = malloc(sizeof *h + elemsize * nelems);
    if (h == NULL)
      return NULL;
    h->count    = 0;
    h->capacity = nelems;
    ptr         = h + 1;
  }
  else if (h->capacity < nelems) {
    h = realloc(h, sizeof *h + nelems * elemsize);
    if (h == NULL)
      return NULL;
    h->capacity = nelems;
    ptr         = h + 1;
  }
  return ptr;
}

Status _arr_remove_impl(void *ptr, size_t const idx, size_t const elemsize)
{
  _ArrHeader *h = _arr_header(ptr);
  if (h && (idx < h->count)) {
    void        *dst = (char *)ptr + idx * elemsize;
    void        *src = (char *)dst + elemsize;
    size_t const len = --(h->count) - idx;
    if (len)
      memmove(dst, src, len * elemsize);
    return OK;
  }
  return OUT_OF_BOUNDS;
}

void *_arr_resize_impl(void *ptr, size_t const elemsize, size_t const count)
{
  size_t const before = arr_len(ptr);
  if (before < count) {  // Needs to grow.
    // Grow geometrically like arr_push, so growing a little at a time (e.g. appending to
    // a string) doesn't realloc on every call.
    size_t const capacity = _arr_capacity(ptr);
    if (capacity < count) {
      size_t const newcap = capacity * 2 > count ? capacity * 2 : count;
      ptr                 = _arr_grow_capacity(ptr, elemsize, newcap);
      if (ptr == NULL) {
        return NULL;
      }
    }
    char *dst = (char *)ptr + (before * elemsize);
    memset(dst, 0, (count - before) * elemsize);
  }
  _ArrHeader *h = _arr_header(ptr);
  if (h)
    h->count = count;
  return ptr;
}

void arr_clear(void *ptr)
{
  _ArrHeader *h = _arr_header(ptr);
  if (h)
    h->count = 0;
}

void _arr_fill_impl(void             *arr,
                    void const *const elem,
                    size_t const      count,
                    size_t const      elemsize)
{
  if (count == 0)
    return;
  char *dst = (char *)arr;
  char *src = (char *)elem;
  memcpy(dst, src, elemsize);
  src = dst;
  dst += elemsize;
  size_t n      = count >> 1;
  size_t filled = 1;
  while (n) {
    memcpy(dst, src, filled * elemsize);
    dst += filled * elemsize;
    filled <<= 1;
    n >>= 1;
  }
  if (filled < count) {
    n = count - filled;
    memcpy(dst, dst - n * elemsize, n * elemsize);
    dst += n * elemsize;
  }
  REQUIRE_WITH_MSG(dst == (char *)arr + count * elemsize,
                   "Should have written up to the end of the array.");
}

Status _arr_swap_remove_impl(void *ptr, size_t const idx, size_t const elemsize)
{
  _ArrHeader *h = _arr_header(ptr);
  if (h && idx < h->count) {
    size_t const last = --(h->count);
    if (idx != last)
      memcpy((char *)ptr + idx * elemsize, (char *)ptr + last * elemsize, elemsize);
    return OK;
  }
  return OUT_OF_BOUNDS;
}

Status _arr_remove_range_impl(void        *ptr,
                              size_t const start,
                              size_t const stop,
                              size_t const elemsize)
{
  _ArrHeader *h = _arr_header(ptr);
  if (h && (start <= stop) && (start <= h->count) && (stop <= h->count)) {
    if (start == stop || start == h->count) {
      return OK;
    }
    char        *dst      = (char *)ptr + start * elemsize;
    size_t const nremoved = stop - start;
    size_t const nshift   = h->count - stop;
    if (nshift)
      memmove(dst, dst + nremoved * elemsize, nshift * elemsize);
    h->count -= nremoved;
    return OK;
  }
  return OUT_OF_BOUNDS;
}

bool arr_is_empty(void *ptr)
{
  _ArrHeader *h = _arr_header(ptr);
  return h == NULL || h->count == 0;
}

// ========== Queue ==========

void *_que_push_grow(void *ptr, size_t const elemsize)
{
  _QueueHeader *h = _que_header(ptr);
  if (h == NULL) {
    // Having a min size that is larger than 1, avoids a bunch of edge cases in the ring
    // buffer logic.
    size_t const MIN_QUEUE_SIZE = 2;
    h                           = malloc(sizeof *h + elemsize * MIN_QUEUE_SIZE);
    if (h == NULL)
      return NULL;
    h->back     = 0;
    h->capacity = MIN_QUEUE_SIZE;
    h->front    = 0;
    ptr         = h + 1;
  }
  else if (((1 + h->back) & (h->capacity - 1)) == h->front) {  // Need to grow.
    // We optimize the modulo calculatins assuming the capacity is always a power of 2
    assert(popcount64(h->capacity) == 1);
    size_t const newcap = h->capacity * 2;
    h                   = realloc(h, sizeof *h + newcap * elemsize);
    if (h == NULL)
      return NULL;
    ptr = h + 1;
    if (h->back < h->front) {
      memmove((char *)ptr + h->capacity * elemsize, ptr, h->back * elemsize);
      h->back += h->capacity;
    }
    h->capacity = newcap;
  }
  return ptr;
}

size_t _que_pushed_back(void *ptr)
{
  _QueueHeader *h = _que_header(ptr);
  REQUIRE_WITH_MSG(h != NULL && ptr != NULL,
                   "This function shouldn't be called on empty queues");
  assert(popcount64(h->capacity) == 1);
  size_t const newback = (1 + h->back) & (h->capacity - 1);
  REQUIRE_WITH_MSG(
    newback != h->front,
    "This should never be called on a queue that doesn't have a large enough buffer");
  size_t const back = h->back;
  h->back           = newback;
  return back;
}

size_t _que_popped_front(void *ptr)
{
  _QueueHeader *h = _que_header(ptr);
  REQUIRE_WITH_MSG(h != NULL && ptr != NULL && h->front != h->back,
                   "This function shouldn't be called on empty queues");
  size_t const front = h->front;
  assert(popcount64(h->capacity) == 1);
  h->front = (1 + h->front) & (h->capacity - 1);
  return front;
}

bool que_is_empty(void *ptr)
{
  _QueueHeader *h = _que_header(ptr);
  return h == NULL || h->front == h->back;
}

size_t que_len(void *ptr)
{
  _QueueHeader *h = _que_header(ptr);
  if (h) {
    if (h->front < h->back)
      return h->back - h->front;
    else if (h->front > h->back)
      return (h->capacity - h->front) + h->back;
  }
  return 0;
}

// ========== Hashmap ==========

typedef struct
{
  size_t bucket;
  size_t slot;
  enum
  {
    INVALID,
    EMPTY,
    OCCUPIED,
  } type;
} Slot;

static Slot find_empty_slot(size_t const       hash,
                            _HashBucket const *buckets,
                            size_t const       nb)
{
  size_t const ibucket = hash % nb;
  for (size_t probe = 0; probe < nb; ++probe) {
    size_t const itry = (ibucket + probe) % nb;
    for (size_t slot = 0; slot < HMAP_BUCKET_SIZE; ++slot) {
      if (buckets[itry].hash[slot] == 0) {
        return (Slot) {.bucket = itry, .slot = slot, .type = EMPTY};
      }
    }
  }
  return (Slot) {.type = INVALID};
}

static Slot find_writable_slot_bin(size_t const       hash,
                                   _HashBucket const *buckets,
                                   size_t const       nb,
                                   void              *keyptr,
                                   size_t const       keysize,
                                   void              *ptr,
                                   size_t const       kvsize)
{
  size_t const ibucket = hash % nb;
  for (size_t probe = 0; probe < nb; ++probe) {
    size_t const itry = (ibucket + probe) % nb;
    for (size_t slot = 0; slot < HMAP_BUCKET_SIZE; ++slot) {
      if (buckets[itry].hash[slot] == 0) {
        return (Slot) {.bucket = itry, .slot = slot, .type = EMPTY};
      }
      else if (buckets[itry].hash[slot] == hash &&
               0 == memcmp((char *)ptr + kvsize * (size_t)buckets[itry].index[slot],
                           keyptr,
                           keysize)) {
        return (Slot) {.bucket = itry, .slot = slot, .type = OCCUPIED};
      }
    }
  }
  return (Slot) {.type = INVALID};
}

static Slot find_writable_slot_str(size_t const       hash,
                                   _HashBucket const *buckets,
                                   size_t const       nb,
                                   char const        *key,
                                   void              *pairs,
                                   size_t const       kvsize)
{
  size_t const ibucket = hash % nb;
  for (size_t probe = 0; probe < nb; ++probe) {
    size_t const itry = (ibucket + probe) % nb;
    for (size_t slot = 0; slot < HMAP_BUCKET_SIZE; ++slot) {
      ptrdiff_t const index = buckets[itry].index[slot];
      char          **keyptr =
        index >= 0 ? (char **)(void *)((char *)pairs + kvsize * (size_t)index) : NULL;
      if (buckets[itry].hash[slot] == 0) {
        return (Slot) {.bucket = itry, .slot = slot, .type = EMPTY};
      }
      else if (buckets[itry].hash[slot] == hash && 0 == strcmp(*keyptr, key)) {
        return (Slot) {.bucket = itry, .slot = slot, .type = OCCUPIED};
      }
    }
  }
  return (Slot) {.type = INVALID};
}

static Slot find_readable_slot_bin(size_t const       hash,
                                   _HashBucket *const buckets,
                                   size_t const       nb,
                                   void              *keyptr,
                                   size_t const       keysize,
                                   void              *pairs,
                                   size_t const       kvsize)
{
  size_t const ibucket = hash % nb;
  for (size_t probe = 0; probe < nb; ++probe) {
    size_t const itry = (ibucket + probe) % nb;
    for (size_t slot = 0; slot < HMAP_BUCKET_SIZE; ++slot) {
      if (buckets[itry].hash[slot] == 0) {
        // No need to keep probing if we reach the end of this bucket.
        return (Slot) {.type = INVALID};
      }
      else if (buckets[itry].hash[slot] == hash &&
               0 == memcmp((char *)pairs + kvsize * (size_t)buckets[itry].index[slot],
                           keyptr,
                           keysize)) {
        return (Slot) {.bucket = itry, .slot = slot, .type = OCCUPIED};
      }
    }
  }
  return (Slot) {.type = INVALID};
}

static Slot find_readable_slot_str(size_t const       hash,
                                   _HashBucket *const buckets,
                                   size_t const       nb,
                                   char const        *key,
                                   void              *pairs,
                                   size_t const       kvsize)
{
  size_t const ibucket = hash % nb;
  for (size_t probe = 0; probe < nb; ++probe) {
    size_t const itry = (ibucket + probe) % nb;
    for (size_t slot = 0; slot < HMAP_BUCKET_SIZE; ++slot) {
      ptrdiff_t const index = buckets[itry].index[slot];
      char          **keyptr =
        index >= 0 ? (char **)(void *)((char *)pairs + kvsize * (size_t)index) : NULL;
      if (buckets[itry].hash[slot] == 0) {
        // No need to keep probing if we reach the end of this bucket.
        return (Slot) {.type = INVALID};
      }
      else if (buckets[itry].hash[slot] == hash && 0 == strcmp(*keyptr, key)) {
        return (Slot) {.bucket = itry, .slot = slot, .type = OCCUPIED};
      }
    }
  }
  return (Slot) {.type = INVALID};
}

static void _hmap_redist_buckets(_HashBucket *src,
                                 size_t const nsrc,
                                 _HashBucket *dst,
                                 size_t const ndst,
                                 size_t      *slots)
{
  memset(dst, 0, ndst * sizeof *dst);
  if (nsrc == 0)
    return;
  _HashBucket const *src_end = src + nsrc;
  while (src != src_end) {
    for (size_t i = 0; i < HMAP_BUCKET_SIZE; ++i) {
      size_t const    hash  = src->hash[i];
      ptrdiff_t const index = src->index[i];
      if (hash == 0 || hash == 1) {
        // Either empty or tombstoned after removing another element.
        continue;
      }
      Slot slot = find_empty_slot(hash, dst, ndst);
      switch (slot.type) {
      case EMPTY:
        dst[slot.bucket].hash[slot.slot]  = hash;
        dst[slot.bucket].index[slot.slot] = index;
        slots[index]                      = slot.bucket * HMAP_BUCKET_SIZE + slot.slot;
        break;
      default:
        REQUIRE_WITH_MSG(false, "Fatal error in hash map. Sorry!");
      }
    }
    ++src;
  }
}

void *_hmap_grow_size(void *ptr, size_t const kvsize, size_t nelems)
{
  if (nelems < HMAP_BUCKET_SIZE) {  // At least one bucket.
    nelems = HMAP_BUCKET_SIZE;
  }
  if (nelems % HMAP_BUCKET_SIZE) {  // Make the element count a multiple of bucket size.
    nelems += HMAP_BUCKET_SIZE - (nelems % HMAP_BUCKET_SIZE);
  }
  size_t const      nbuckets = nelems / HMAP_BUCKET_SIZE;
  _HashTableHeader *h        = _hmap_header(ptr);
  if (h == NULL) {
    size_t const bufsize = sizeof *h + kvsize * nelems;
    h                    = malloc(bufsize);
    if (h == NULL)
      return NULL;
    memset(h, 0, bufsize);
    h->n_total   = nelems;
    h->n_removed = 0;
    h->n_used    = 0;
    h->buckets   = NULL;
    arr_resize(h->buckets, nbuckets);
    size_t const INVALID_IDX = SIZE_MAX;
    arr_resize(h->slots, nelems);
    arr_fill(h->slots, INVALID_IDX);
    ptr = h + 1;
  }
  else if (h->n_total < nelems) {
    h = realloc(h, sizeof *h + kvsize * nelems);
    if (h == NULL)
      return NULL;
    size_t const oldtotal = h->n_total;
    REQUIRE_WITH_MSG((oldtotal % HMAP_BUCKET_SIZE) == 0, "Hash map is corrupt. Sorry!");
    arr_clear(h->temp_buckets);
    arr_resize(h->temp_buckets, nbuckets);  // Zeroes out.
    arr_resize(h->slots, nelems);
    size_t const INVALID_IDX = SIZE_MAX;
    arr_fill(h->slots, INVALID_IDX);
    ptr = h + 1;
    _hmap_redist_buckets(
      h->buckets, oldtotal / HMAP_BUCKET_SIZE, h->temp_buckets, nbuckets, h->slots);
    h->n_total   = nelems;
    h->n_removed = 0;  // We don't carry over tombstones during redistribution.
    {                  // Swap the buckets.
      _HashBucket *temp = h->temp_buckets;
      h->temp_buckets   = h->buckets;
      h->buckets        = temp;
    }
  }
  return ptr;
}

// Simple FNV-1a hash function for strings
static inline size_t fnv_hash_str(const char *key)
{
  REQUIRE_WITH_MSG(key != NULL, "String keys can't be NULL.");
  const size_t FNV_OFFSET_BASIS = 14695981039346656037ULL;
  const size_t FNV_PRIME        = 1099511628211ULL;
  size_t       hash             = FNV_OFFSET_BASIS;
  while (*key) {
    hash ^= (size_t)*key++;
    hash *= FNV_PRIME;
  }
  // Avoid sentinel values.
  if (hash < 2)
    hash += 2;
  return hash;
}

// FNV-1a hash for arbitrary data
static inline size_t fnv_hash_bytes(const void *data, size_t len)
{
  if (!data || len == 0)
    return 0;
  const size_t         FNV_OFFSET_BASIS = 14695981039346656037ULL;
  const size_t         FNV_PRIME        = 1099511628211ULL;
  size_t               hash             = FNV_OFFSET_BASIS;
  const unsigned char *bytes            = (const unsigned char *)data;
  for (size_t i = 0; i < len; i++) {
    hash ^= bytes[i];
    hash *= FNV_PRIME;
  }
  // Avoid sentinel values.
  if (hash < 2)
    hash += 2;
  return hash;
}

static inline void *_hmap_grow_if_needed(void *ptr, size_t const kvsize)
{
  _HashTableHeader *h = _hmap_header(ptr);
  if (h == NULL) {
    size_t const newtotal = HMAP_BUCKET_SIZE;
    ptr                   = _hmap_grow_size(ptr, kvsize, newtotal);
    h                     = _hmap_header(ptr);
  }
  else if ((h->n_used + h->n_removed) >= (3 * h->n_total / 4)) {
    size_t newtotal = h->n_total * 2;
    ptr             = _hmap_grow_size(ptr, kvsize, newtotal);
    h               = _hmap_header(ptr);
  }
  REQUIRE_WITH_MSG(h->n_total % HMAP_BUCKET_SIZE == 0, "Corrupted hash map. Sorry.");
  return ptr;
}

// Inserts the key if it's missing, and records the entry's index and whether it was
// inserted in the header (`last_index`, `last_inserted`) for the hmap_*put macros.
void _hmap_get_or_put_bin_impl(void       **ptr,
                               size_t const kvsize,
                               void        *keyptr,
                               size_t const keysize)
{
  *ptr                   = _hmap_grow_if_needed(*ptr, kvsize);
  _HashTableHeader *h    = _hmap_header(*ptr);
  size_t const      hash = fnv_hash_bytes(keyptr, keysize);
  Slot const        slot = find_writable_slot_bin(
    hash, h->buckets, h->n_total / HMAP_BUCKET_SIZE, keyptr, keysize, *ptr, kvsize);
  switch (slot.type) {
  case INVALID:  // Should never happen.
    REQUIRE_WITH_MSG(false, "[ERROR] Hash map slots are all full.");
    return;
  case EMPTY: {
    size_t const index = h->n_used++;
    REQUIRE_WITH_MSG(h->n_used < h->n_total, "Hashmap is not the correct size");
    memcpy((char *)(*ptr) + index * kvsize, keyptr, keysize);
    h->buckets[slot.bucket].hash[slot.slot]  = hash;
    h->buckets[slot.bucket].index[slot.slot] = (ptrdiff_t)index;
    h->slots[index]                          = slot.bucket * HMAP_BUCKET_SIZE + slot.slot;
    h->last_index                            = index;
    h->last_inserted                         = true;
    return;
  }
  case OCCUPIED:
    h->last_index    = (size_t)h->buckets[slot.bucket].index[slot.slot];
    h->last_inserted = false;
    return;
  };
  REQUIRE_WITH_MSG(false, "Unreachable");
}

// Same as _hmap_get_or_put_bin_impl, for string keys.
void _hmap_get_or_put_str_impl(void **ptr, size_t const kvsize, char const *key)
{
  *ptr                   = _hmap_grow_if_needed(*ptr, kvsize);
  _HashTableHeader *h    = _hmap_header(*ptr);
  size_t const      hash = fnv_hash_str(key);
  Slot const        slot = find_writable_slot_str(
    hash, h->buckets, h->n_total / HMAP_BUCKET_SIZE, key, *ptr, kvsize);
  switch (slot.type) {
  case INVALID:  // Should never happen.
    REQUIRE_WITH_MSG(false, "[ERROR] Hash map slots are all full.");
    return;
  case EMPTY: {
    size_t const index = h->n_used++;
    REQUIRE_WITH_MSG(h->n_used < h->n_total, "Hashmap is not the correct size");
    *(char const **)(void *)((char *)(*ptr) + index * kvsize) = key;
    h->buckets[slot.bucket].hash[slot.slot]                   = hash;
    h->buckets[slot.bucket].index[slot.slot]                  = (ptrdiff_t)index;
    h->slots[index]  = slot.bucket * HMAP_BUCKET_SIZE + slot.slot;
    h->last_index    = index;
    h->last_inserted = true;
    return;
  }
  case OCCUPIED:
    h->last_index    = (size_t)h->buckets[slot.bucket].index[slot.slot];
    h->last_inserted = false;
    return;
  };
  REQUIRE_WITH_MSG(false, "Unreachable");
}

size_t hmap_len(void *ptr)
{
  _HashTableHeader *h = _hmap_header(ptr);
  if (h)
    return h->n_used;
  return 0;
}

void _hmap_free_impl(void *ptr)
{
  _HashTableHeader *h = _hmap_header(ptr);
  if (h) {
    arr_free(h->buckets);
    arr_free(h->temp_buckets);
    arr_free(h->slots);
    free(h);
  }
}

void *_hmap_get_bin_impl(void        *ptr,
                         size_t const kvsize,
                         void        *keyptr,
                         size_t const keysize)
{
  _HashTableHeader *h = _hmap_header(ptr);
  if (h) {
    size_t const hash = fnv_hash_bytes(keyptr, keysize);
    Slot const   slot = find_readable_slot_bin(
      hash, h->buckets, h->n_total / HMAP_BUCKET_SIZE, keyptr, keysize, ptr, kvsize);
    switch (slot.type) {
    case EMPTY:  // Should never happen.
      REQUIRE_WITH_MSG(false, "[ERROR] Hash map slots are all full.");
      return NULL;
    case INVALID:
      return NULL;
    case OCCUPIED:
      return (char *)ptr + kvsize * (size_t)h->buckets[slot.bucket].index[slot.slot];
    };
  }
  return NULL;
}

void *_hmap_get_str_impl(void *ptr, size_t const kvsize, char const *key)
{
  _HashTableHeader *h = _hmap_header(ptr);
  if (h) {
    size_t const hash = fnv_hash_str(key);
    Slot const   slot = find_readable_slot_str(
      hash, h->buckets, h->n_total / HMAP_BUCKET_SIZE, key, ptr, kvsize);
    switch (slot.type) {
    case EMPTY:  // Should never happen.
      REQUIRE_WITH_MSG(false, "[ERROR] Hash map slots are all full.");
      return NULL;
    case INVALID:
      return NULL;
    case OCCUPIED:
      return (char *)ptr + kvsize * (size_t)h->buckets[slot.bucket].index[slot.slot];
    };
  }
  return NULL;
}

static void _hmap_compact(void *ptr)
{
  _HashTableHeader *h        = _hmap_header(ptr);
  size_t const      nbuckets = (h->n_total / HMAP_BUCKET_SIZE);
  arr_clear(h->temp_buckets);
  arr_resize(h->temp_buckets, nbuckets);
  arr_resize(h->slots, h->n_total);
  size_t const INVALID_IDX = SIZE_MAX;
  arr_fill(h->slots, INVALID_IDX);
  _hmap_redist_buckets(h->buckets, nbuckets, h->temp_buckets, nbuckets, h->slots);
  h->n_removed = 0;
  {  // Swap the buckets.
    _HashBucket *temp = h->temp_buckets;
    h->temp_buckets   = h->buckets;
    h->buckets        = temp;
  }
}

void _hmap_remove_bin_impl(void        *ptr,
                           size_t const kvsize,
                           void        *keyptr,
                           size_t const keysize)
{
  _HashTableHeader *h = _hmap_header(ptr);
  if (h) {
    size_t const hash = fnv_hash_bytes(keyptr, keysize);
    Slot const   slot = find_readable_slot_bin(
      hash, h->buckets, h->n_total / HMAP_BUCKET_SIZE, keyptr, keysize, ptr, kvsize);
    switch (slot.type) {
    case EMPTY:  // Should never happen.
      REQUIRE_WITH_MSG(false, "[ERROR] Hash map slots are all full.");
    case INVALID:  // Doesn't contain the key. Do nothing.
      break;
    case OCCUPIED: {
      _HashBucket *bucket      = h->buckets + slot.bucket;
      bucket->hash[slot.slot]  = 1;
      size_t const index       = (size_t)bucket->index[slot.slot];
      bucket->index[slot.slot] = -1;
      REQUIRE_WITH_MSG(slot.bucket * HMAP_BUCKET_SIZE + slot.slot == h->slots[index],
                       "The mapping between items and slots should be consistent.");
      size_t const last = h->n_used - 1;
      if (index != last) {
        memcpy((char *)ptr + index * kvsize, (char *)ptr + last * kvsize, kvsize);
        size_t const s                                               = h->slots[last];
        h->buckets[s / HMAP_BUCKET_SIZE].index[s % HMAP_BUCKET_SIZE] = (ptrdiff_t)index;
        h->slots[index]                                              = s;
      }
      h->slots[last] = SIZE_MAX;
      --h->n_used;
      ++h->n_removed;
      if (h->n_removed > h->n_total / 4) {
        _hmap_compact(ptr);
      }
    }
    };
  }
}

void hmap_clear(void *ptr)
{
  _HashTableHeader *h = _hmap_header(ptr);
  if (h == NULL) {
    return;
  }
  h->n_used    = 0;
  h->n_removed = 0;
  memset(h->buckets, 0, arr_len(h->buckets) * sizeof(_HashBucket));
  memset(h->temp_buckets, 0, arr_len(h->temp_buckets) * sizeof(_HashBucket));
  size_t const INVALID_IDX = SIZE_MAX;
  arr_fill(h->slots, INVALID_IDX);
  h->last_inserted = 0;
}

void _hmap_remove_str_impl(void *ptr, size_t const kvsize, char const *key)
{
  _HashTableHeader *h = _hmap_header(ptr);
  if (h) {
    size_t const hash = fnv_hash_str(key);
    Slot const   slot = find_readable_slot_str(
      hash, h->buckets, h->n_total / HMAP_BUCKET_SIZE, key, ptr, kvsize);
    switch (slot.type) {
    case EMPTY:  // Should never happen.
      REQUIRE_WITH_MSG(false, "[ERROR] Hash map slots are all full.");
    case INVALID:  // Doesn't contain the key. Do nothing.
      break;
    case OCCUPIED: {
      _HashBucket *bucket      = h->buckets + slot.bucket;
      bucket->hash[slot.slot]  = 1;
      size_t const index       = (size_t)bucket->index[slot.slot];
      bucket->index[slot.slot] = -1;
      REQUIRE_WITH_MSG(slot.bucket * HMAP_BUCKET_SIZE + slot.slot == h->slots[index],
                       "The mapping between items and slots should be consistent.");
      size_t const last = h->n_used - 1;
      if (index != last) {
        memcpy((char *)ptr + index * kvsize, (char *)ptr + last * kvsize, kvsize);
        size_t const s                                               = h->slots[last];
        h->buckets[s / HMAP_BUCKET_SIZE].index[s % HMAP_BUCKET_SIZE] = (ptrdiff_t)index;
        h->slots[index]                                              = s;
      }
      h->slots[last] = SIZE_MAX;
      --h->n_used;
      ++h->n_removed;
      if (h->n_removed > h->n_total / 4) {
        _hmap_compact(ptr);
      }
    }
    };
  }
}

// ========== String ==========

Status _str_remove_impl(char *const ptr, size_t const idx)
{
  if (idx < str_len(ptr)) {
    return _arr_remove_impl(ptr, idx, sizeof(char));
  }
  return OUT_OF_BOUNDS;
}

char *_str_push_impl(char *ptr, char val)
{
  size_t newlen = arr_len(ptr) + 1;
  if (newlen < 2) {  // Needs to contain at the very least val and a null terminator.
    newlen = 2;
  }
  arr_resize(ptr, newlen);
  if (ptr == NULL) {
    return NULL;
  }
  char *end = arr_end(ptr);
  *(--end)  = '\0';
  *(--end)  = val;
  return ptr;
}

void str_clear(char *ptr)
{
  _ArrHeader *h = _arr_header(ptr);
  if (h != NULL) {
    h->count = 1;
    ptr[0]   = '\0';
  }
}

char *_str_push_str_impl(char *ptr, char const *tail)
{
  size_t const extra  = strlen(tail);
  size_t const oldlen = str_len(ptr);
  size_t const newlen = oldlen + extra + 1;  // Add 1 for null terminator.
  // `tail` may point into `ptr` (e.g. appending a string to itself), and the resize below
  // can move `ptr`. Remember where it was, to find it again after.
  bool const inside = ptr != NULL && (uintptr_t)tail >= (uintptr_t)ptr &&
                      (uintptr_t)tail < (uintptr_t)(ptr + arr_len(ptr));
  size_t const offset = inside ? (size_t)(tail - ptr) : 0;
  arr_resize(ptr, newlen);
  if (ptr == NULL) {
    return ptr;
  }
  if (inside) {
    tail = ptr + offset;
  }
  // Copy chars.
  memcpy(ptr + oldlen, tail, extra);
  ptr[newlen - 1] = '\0';
  return ptr;
}

char *_str_push_sv_impl(char *ptr, StrView sv)
{
  size_t const current_len = str_len(ptr);
  size_t const extra       = sv_len(sv);
  size_t const final_len   = current_len + extra + 1;  // Add 1 for null terminator.
  // `sv.start` may point into `ptr` (e.g. appending a string to itself), and the resize
  // below can move `ptr`. Remember where it was, to find it again after.
  bool const inside = ptr != NULL && (uintptr_t)sv.start >= (uintptr_t)ptr &&
                      (uintptr_t)sv.start < (uintptr_t)(ptr + arr_len(ptr));
  size_t const offset = inside ? (size_t)(sv.start - ptr) : 0;
  arr_resize(ptr, final_len);
  if (ptr == NULL) {
    return ptr;
  }
  char *to_append = inside ? ptr + offset : sv.start;
  // Copy the chars.
  if (extra > 0) {
    memcpy(ptr + current_len, to_append, extra);
  }
  ptr[final_len - 1] = '\0';
  return ptr;
}

bool str_eq(char *const a, char *const b)
{
  if (a == NULL || b == NULL) {
    return a == b;
  }
  size_t const n = strlen(a);
  if (n != strlen(b)) {
    return false;
  }
  if (n == 0) {
    return true;
  }
  return memcmp(a, b, n) == 0;
}

// ========== String view ==========

StrView sv_from_str(char *str)
{
  char *end = NULL;
  if (str) {
    end = str + strlen(str);
  }
  return (StrView) {.start = str, .end = end};
}

StrView sv_trim_left(StrView sv)
{
  if (sv.start != NULL && sv.end != NULL) {
    while (sv.start < sv.end && isspace((int)(*sv.start))) {
      ++sv.start;
    }
    return sv;
  }
  else {
    return (StrView) {0};
  }
}

StrView sv_trim_right(StrView sv)
{
  if (sv.start != NULL && sv.end != NULL) {
    while (sv.end > sv.start && isspace((int)(*(sv.end - 1)))) {
      --sv.end;
    }
    return sv;
  }
  else {
    return (StrView) {0};
  }
}

StrView sv_split_at_delim(StrView *sv, char const delim)
{
  if (sv->start != NULL && sv->end != NULL) {
    void *mid = memchr(sv->start, delim, sv_len(*sv));
    if (mid != NULL) {
      char *start = sv->start;
      sv->start   = (char *)mid + 1;
      return (StrView) {.start = start, .end = mid};
    }
    else {
      StrView out = *sv;
      sv->start   = NULL;
      sv->end     = NULL;
      return out;
    }
  }
  else {
    return (StrView) {0};
  }
}

bool sv_starts_with(StrView const sv, char const *const prefix)
{
  size_t const n = sv_len(sv);
  if (n == 0 || prefix == NULL) {
    return false;
  }
  size_t const preflen = strlen(prefix);
  if (preflen > n) {
    return false;
  }
  return memcmp(sv.start, prefix, preflen) == 0;
}

bool sv_ends_with(StrView const sv, char const *const suffix)
{
  size_t const n = sv_len(sv);
  if (n == 0 || suffix == NULL) {
    return false;
  }
  size_t const suflen = strlen(suffix);
  if (suflen > n) {
    return false;
  }
  return memcmp(sv.end - suflen, suffix, suflen) == 0;
}

bool sv_contains_str(StrView const sv, char const *const needle)
{
  if (needle == NULL || sv.start == NULL || sv.end == NULL) {
    return false;
  }
  // NOTE: GCC extension has the function `memmem` but writing this out to not depend on
  // the extension.
  size_t const nlen = strlen(needle);
  size_t       slen = sv_len(sv);
  if (nlen > slen || nlen == 0) {
    return false;
  }
  char *ptr = sv.start;
  do {
    char *found = memchr(ptr, *needle, slen);
    if (found == NULL) {
      return false;
    }
    slen -= (size_t)(found - ptr);
    if (nlen > slen) {
      return false;
    }
    if (0 == memcmp(found, needle, nlen)) {
      return true;
    }
    ptr = found + 1;
    --slen;
  } while (true);
}

char *sv_find(StrView sv, char const c)
{
  if (sv.start == NULL || sv.end == NULL) {
    return NULL;
  }
  return memchr(sv.start, c, sv_len(sv));
}

char *sv_rfind(StrView sv, char const c)
{
  if (sv.start != NULL && sv.end != NULL && sv.start < sv.end) {
    char *ptr = sv.end - 1;
    while (ptr > sv.start && *ptr != c) {
      --ptr;
    }
    if (*ptr == c) {
      return ptr;
    }
    else {
      return NULL;
    }
  }
  else {
    return NULL;
  }
}

bool sv_strip_prefix(StrView *sv, char const *const prefix)
{
  if (sv == NULL) {
    return false;
  }
  size_t const n = sv_len(*sv);
  if (n == 0 || prefix == NULL) {
    return false;
  }
  size_t const preflen = strlen(prefix);
  if (preflen > n) {
    return false;
  }
  if (memcmp(sv->start, prefix, preflen) == 0) {
    sv->start += preflen;
    return true;
  }
  else {
    return false;
  }
}

bool sv_strip_suffix(StrView *sv, char const *const suffix)
{
  if (sv == NULL) {
    return false;
  }
  size_t const n = sv_len(*sv);
  if (n == 0 || suffix == NULL) {
    return false;
  }
  size_t const suflen = strlen(suffix);
  if (suflen > n) {
    return false;
  }
  if (memcmp(sv->end - suflen, suffix, suflen) == 0) {
    sv->end -= suflen;
    return true;
  }
  else {
    return false;
  }
}

StrView sv_slice(StrView sv, size_t const start, size_t const end)
{
  if (sv.start == NULL || sv.end == NULL) {
    return sv;
  }
  if (start <= end && end <= sv_len(sv)) {
    sv.end   = sv.start + end;
    sv.start = sv.start + start;
  }
  else {  // Invalid indexing, return empty StrView.
    sv.start = NULL;
    sv.end   = NULL;
  }
  return sv;
}

bool sv_eq(StrView const a, StrView const b)
{
  size_t const n = sv_len(a);
  if (n != sv_len(b)) {
    return false;
  }
  if (n == 0) {
    return true;
  }
  return memcmp(a.start, b.start, n) == 0;
}

// ========== File ==========

char const *read_file_as_string(char const *path)
{
  char   *result = NULL;
  FILE   *f      = fopen(path, "rb");
  int64_t count  = 0;
  if (f == NULL) {
    goto defer;
  }
  if (fseek(f, 0, SEEK_END) < 0) {
    goto defer;
  }
#ifndef _WIN32
  count = ftell(f);
#else
  m = _telli64(_fileno(f));
#endif
  if (count < 0) {
    goto defer;
  }
  if (fseek(f, 0, SEEK_SET) < 0) {
    goto defer;
  }
  arr_resize(result, count + 1);
  result[count]        = '\0';
  size_t const n_items = fread(result, count, 1, f);
  if (ferror(f) || n_items != 1) {
    fprintf(stderr, "Unable to read file %s\n", path);
    arr_free(result);
    goto defer;
  }
defer:
  if (f) {
    fclose(f);
  }
  return result;
}
