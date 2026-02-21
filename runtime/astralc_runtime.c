// ============================================
// AstraLang Runtime com GC Simples (Mark-Sweep)
// ============================================

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>

#define MAX_OBJECTS 10000
#define INITIAL_HEAP_SIZE 16 * 1024 * 1024  // 16MB

// Forward declarations
static void mark_object_impl(ObjectHeader* obj);
static void mark_roots(void);
void astralc_collect(void);

// Tipos de objetos
typedef enum {
    OBJ_INT,
    OBJ_FLOAT,
    OBJ_STRING,
    OBJ_ARRAY,
    OBJ_STRUCT,
    OBJ_CLOSURE,
} ObjectType;

// Cabeçalho de objeto
typedef struct ObjectHeader {
    unsigned int size;
    ObjectType type;
    int marked;
    struct ObjectHeader* next;
} ObjectHeader;

// Arena de memória
static char* heap_start = NULL;
static char* heap_end = NULL;
static char* alloc_ptr = NULL;
static ObjectHeader* all_objects = NULL;
static int object_count = 0;

// Inicializar o runtime
void astralc_init(void) {
    heap_start = (char*)malloc(INITIAL_HEAP_SIZE);
    if (!heap_start) {
        fprintf(stderr, "Failed to allocate heap\n");
        exit(1);
    }
    heap_end = heap_start + INITIAL_HEAP_SIZE;
    alloc_ptr = heap_start;
    all_objects = NULL;
    object_count = 0;
}

// Alocar memória com GC
void* astralc_alloc(size_t size) {
    // Alinhar tamanho
    size = (size + 7) & ~7;
    size_t total_size = sizeof(ObjectHeader) + size;
    
    // Verificar se há espaço
    if (alloc_ptr + total_size > heap_end) {
        // Coletar lixo e tentar novamente
        astralc_collect();
        
        if (alloc_ptr + total_size > heap_end) {
            // Expandir heap
            fprintf(stderr, "Warning: Out of memory, forcing collection\n");
            astralc_collect();
        }
    }
    
    // Alocar
    ObjectHeader* obj = (ObjectHeader*)alloc_ptr;
    obj->size = size;
    obj->type = OBJ_STRUCT;
    obj->marked = 0;
    obj->next = all_objects;
    all_objects = obj;
    
    alloc_ptr += total_size;
    object_count++;
    
    return (void*)(obj + 1);
}

// Alocar memória com zero-fill
void* astralc_alloc_zero(size_t size) {
    void* ptr = astralc_alloc(size);
    memset(ptr, 0, size);
    return ptr;
}

// Alocar array
void* astralc_alloc_array(size_t count, size_t size) {
    return astralc_alloc(count * size);
}

// Realocar memória
void* astralc_realloc(void* ptr, size_t size) {
    if (!ptr) return astralc_alloc(size);
    
    ObjectHeader* obj = ((ObjectHeader*)ptr) - 1;
    void* new_ptr = astralc_alloc(size);
    memcpy(new_ptr, ptr, obj->size < size ? obj->size : size);
    return new_ptr;
}

// Liberar memória
void astralc_free(void* ptr) {
    // Com GC, não precisamos liberar manualmente
    // Mas fornecemos para compatibilidade
}

// Marcar objeto e seus filhos
void mark_object(ObjectHeader* obj) {
    if (!obj || obj->marked) return;
    
    obj->marked = 1;
    
    // Se for um array ou struct, marcar campos
    // (simplificado - em versão completa, dependeria do tipo)
    if (obj->type == OBJ_ARRAY || obj->type == OBJ_STRUCT) {
        // Para arrays, marcar elementos
        char* data = (char*)(obj + 1);
        size_t num_elements = obj->size / sizeof(void*);
        for (size_t i = 0; i < num_elements; i++) {
            void** elem = (void**)(data + i * sizeof(void*));
            if (*elem) {
                mark_object(((ObjectHeader*)*elem) - 1);
            }
        }
    }
}

// Marcar todos os objetos acessíveis (raízes)
void mark_roots(void) {
    // Em versão completa, aqui seriamScaneadas as variáveis globais e stack
    // Por agora, apenas marcamos objetos recentemente alocados como raízes
}

// Coletar lixo - Mark and Sweep
void astralc_collect(void) {
    // Fase 1: Marcar
    mark_roots();
    
    // Marcar a partir de objetos conhecidos
    ObjectHeader* obj = all_objects;
    while (obj) {
        // Marcar filhos de cada objeto
        if (obj->type == OBJ_STRUCT || obj->type == OBJ_ARRAY) {
            char* data = (char*)(obj + 1);
            size_t num_ptrs = obj->size / sizeof(void*);
            for (size_t i = 0; i < num_ptrs; i++) {
                void** ptr = (void**)(data + i * sizeof(void*));
                if (*ptr) {
                    mark_object(((ObjectHeader*)*ptr) - 1);
                }
            }
        }
        obj = obj->next;
    }
    
    // Fase 2: Sweep (libera objetos não marcados)
    ObjectHeader* prev = NULL;
    obj = all_objects;
    while (obj) {
        if (!obj->marked) {
            // Não marcado - remover da lista
            if (prev) {
                prev->next = obj->next;
            } else {
                all_objects = obj->next;
            }
            object_count--;
        } else {
            // Marcado - desmarcar para próxima coleção
            obj->marked = 0;
            prev = obj;
        }
        obj = obj->next;
    }
    
    // Compactar heap (simplificado)
    // Em versão completa, seria implementado compaction
}

// Obter memória em uso
size_t astralc_get_heap_size(void) {
    return alloc_ptr - heap_start;
}

// Obter memória livre
size_t astralc_get_free_bytes(void) {
    return heap_end - alloc_ptr;
}

// Verificar se pointer é válido
int astralc_is_valid_ptr(void* ptr) {
    char* p = (char*)ptr;
    return (p >= heap_start && p < heap_end) ? 1 : 0;
}

// String functions
char* astralc_string_concat(char* a, char* b) {
    size_t len_a = strlen(a);
    size_t len_b = strlen(b);
    char* result = (char*)astralc_alloc(len_a + len_b + 1);
    strcpy(result, a);
    strcat(result, b);
    return result;
}

char* astralc_string_clone(char* s) {
    char* copy = (char*)astralc_alloc(strlen(s) + 1);
    strcpy(copy, s);
    return copy;
}

int astralc_string_length(char* s) {
    return strlen(s);
}

// Array functions
void* astralc_array_create(size_t size) {
    return astralc_alloc(size);
}

void* astralc_array_get(void* arr, size_t index, size_t element_size) {
    return ((char*)arr) + (index * element_size);
}

void astralc_array_set(void* arr, size_t index, void* value, size_t element_size) {
    memcpy(((char*)arr) + (index * element_size), value, element_size);
}

// Printf wrapper
int astralc_printf(char* format, ...) {
    va_list args;
    va_start(args, format);
    int result = vprintf(format, args);
    va_end(args);
    return result;
}

// Inicialização automática
__attribute__((constructor))
static void init_runtime(void) {
    astralc_init();
}
