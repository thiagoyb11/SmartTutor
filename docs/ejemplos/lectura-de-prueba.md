---
subtema: "1.1"
estado: en curso
---

# 1.1 Lectura de prueba del renderizador

Esta lectura mezcla todo lo que la app sabe mostrar (HU-08). Si algo se ve como texto plano, falta soporte.

> [!tip] Mientras leés, buscá
> - Qué se ve en cada bloque.
> - Si los colores y los íconos de los callouts tienen sentido.

## Texto, listas y resaltado

Un **concepto clave**, algo en *cursiva*, ~~algo tachado~~, `código en línea` y una frase ==resaltada como en Obsidian==.

- [x] Una tarea hecha
- [ ] Una tarea pendiente

Una nota al pie.[^1]

[^1]: Las notas al pie salen al final de la lectura.

## Tabla

| Método HTTP | Para qué | Idempotente |
|---|---|---|
| GET | leer | sí |
| POST | crear | no |
| PUT | reemplazar | sí |

## Fórmulas (LaTeX)

En línea: la energía es $E = mc^2$ y la media es $\bar{x} = \frac{1}{n}\sum_{i=1}^{n} x_i$.

En bloque:

$$
\int_0^{\infty} e^{-x^2}\,dx = \frac{\sqrt{\pi}}{2}
$$

## Química

$$
\ce{C6H12O6 + 6 O2 -> 6 CO2 + 6 H2O}
$$

## Diagrama (Mermaid)

```mermaid
stateDiagram-v2
    [*] --> Nuevo
    Nuevo --> Listo
    Listo --> Ejecutando: planificador
    Ejecutando --> Bloqueado: pide E/S
    Bloqueado --> Listo: termina la E/S
    Ejecutando --> Terminado
```

## Código

```java
@RestController
@RequestMapping("/api/alumnos")
public class AlumnoController {
    @GetMapping("/{id}")
    public Alumno buscar(@PathVariable Long id) {
        return servicio.buscar(id);
    }
}
```

> [!warning] Ojo con el cursor
> El `ResultSet` arranca **antes** de la primera fila: sin `next()` no hay datos.

> [!danger] Error frecuente
> Concatenar parámetros en el SQL abre la puerta a la inyección.

<script>alert("esto no se tiene que ejecutar")</script>
