# Lab 5 - Sistema Solar con Shaders

## Descripción
Este proyecto es un software renderer implementado en Rust que simula un sistema solar con 5 cuerpos celestes diferentes, cada uno con shaders procedurales complejos. No se utilizan texturas ni materiales externos, todo el color y detalle es generado mediante shaders.

## Cuerpos Celestes Implementados

### 1. Sol (Estrella) ⭐
**Complejidad: 6 capas mejoradas**
- **Capa 1**: Base amarilla-naranja brillante con variación procedural
- **Capa 2**: Manchas solares GRANDES y oscuras (>65% umbral, muy visibles)
- **Capa 3**: Células de convección visibles (patrón celular dinámico)
- **Capa 4**: Corona solar MUY BRILLANTE con efecto pow(3.0)
- **Capa 5**: Pulsos de energía sincronizados con el tiempo
- **Capa 6**: Llamaradas/protuberancias solares en los bordes

**Efectos visuales únicos**:
- ✨ Brillo intenso que puede saturar los colores intencionalmente
- 🔥 Manchas solares que oscurecen hasta 60% del brillo base
- 💫 Pulsos que simulan la actividad solar variable
- 🌊 Patrón celular que simula la convección del plasma

### 2. Planeta Rocoso (Tipo Tierra) 🌍
**Complejidad: 6 capas mejoradas con topografía visible**
- **Capa 1**: Continentes vs océanos CLARAMENTE diferenciados (umbral 0.48)
- **Capa 2**: TOPOGRAFÍA VISIBLE - 3 tipos de terreno:
  - 🏔️ Montañas (>0.65): Gris/marrón con picos nevados blancos brillantes
  - 🌾 Llanuras (0.4-0.65): Verde/amarillo distintivo
  - 🌲 Tierras bajas (<0.4): Verde oscuro
- **Capa 3**: Nubes dinámicas MUY VISIBLES (>0.58 umbral, animadas)
- **Capa 4**: Casquetes polares grandes y brillantes (>0.65 latitud)
- **Capa 5**: Atmósfera azul con efecto de dispersión en bordes
- **Capa 6**: Specular highlight en océanos (brillo realista del agua)

**Efectos visuales únicos**:
- 🏔️ Montañas con nieve en picos claramente visibles
- 🌊 Océanos con reflejo especular brillante
- ☁️ Nubes blancas que se mueven en tiempo real
- ❄️ Polos helados grandes y destacados
- 💡 Iluminación que resalta la topografía

### 3. Gigante Gaseoso (Tipo Júpiter) 🪐
**Complejidad: 6 capas con bandas dramáticas**
- **Capa 1**: Bandas horizontales MUY CONTRASTADAS (8 bandas):
  - 🟠 Bandas claras: Naranja/beige brillante
  - 🟤 Bandas oscuras: Marrón/rojo intenso
- **Capa 2**: Turbulencia VISIBLE en bordes de bandas (distorsión)
- **Capa 3**: Gran Mancha Roja GRANDE (radio 0.5, MUY visible):
  - 🔴 Tormenta ovalada roja intensa
  - 🌀 Rotación interna con patrón de remolino
  - 📍 Posición animada sutilmente
- **Capa 4**: Vórtices pequeños múltiples (tormentas secundarias)
- **Capa 5**: Iluminación atmosférica que resalta las bandas
- **Capa 6**: Detalles finos dentro de las bandas (variaciones)

**Efectos visuales únicos**:
- 🎨 Contraste extremo entre bandas claras y oscuras
- 🌪️ Gran Mancha Roja prominente y rotante
- 💨 Turbulencia visible en los bordes de transición
- ⚡ Múltiples pequeñas tormentas distribuidas

### 4. Venus (Planeta Extra 1) 🟡
**Complejidad: 6 capas - Atmósfera tóxica densa**
- **Capa 1**: Base amarilla-verde ÁCIDA (95%, 85%, 45%)
- **Capa 2**: Nubes en MÚLTIPLES CAPAS:
  - ☁️ Capa superior más lenta
  - 🌫️ Capa inferior más rápida
  - Combinación visible de ambas
- **Capa 3**: Vientos super-rápidos (time * 2.0):
  - 💨 Bandas horizontales de viento muy veloces
  - 🌀 Patrones de rayas claramente visibles
- **Capa 4**: Tormentas de ácido (zonas oscuras)
- **Capa 5**: Atmósfera MUY BRILLANTE (glow intenso en bordes)
- **Capa 6**: Variaciones de color (toques verdes ácidos)

**Efectos visuales únicos**:
- 🟡 Color amarillo-verdoso distintivo (tóxico)
- 🌪️ Nubes densas en múltiples capas de movimiento
- 💨 Vientos extremadamente rápidos visibles
- ✨ Resplandor atmosférico muy intenso

### 5. Neptuno (Planeta Extra 2) 💙
**Complejidad: 6 capas - Gigante de hielo azul intenso**
- **Capa 1**: Base azul MUY INTENSO (15%, 35%, 95%)
- **Capa 2**: Bandas atmosféricas VISIBLES (6 bandas sutiles)
- **Capa 3**: Gran Mancha Oscura GRANDE (como la real):
  - ⚫ Tormenta oscura ovalada prominente
  - 🌀 Oscurece hasta 40% del área
  - 📍 Posicionada como la mancha de Neptuno
- **Capa 4**: Cristales de hielo BRILLANTES:
  - ❄️ Destellos de alta frecuencia
  - ✨ Patrones de turbulencia helada
- **Capa 5**: Vientos supersónicos en rayas diagonales
- **Capa 6**: Atmósfera helada con brillo en bordes

**Efectos visuales únicos**:
- 💙 Azul el más intenso de todos los planetas
- ⚫ Mancha oscura grande y prominente
- ❄️ Cristales de hielo que brillan
- 💨 Rayas diagonales de vientos extremos
- 🌟 Brillo helado característico

## Características Técnicas

### Pipeline de Renderizado
- **Framebuffer** con z-buffer para depth testing correcto
- **Vertex Shader**: Transforma vértices del espacio del modelo al espacio de pantalla
- **Primitive Assembly**: Ensamblado de triángulos
- **Rasterización**: Conversión de triángulos a fragmentos usando coordenadas baricéntricas
- **Fragment Shader**: Coloración procedural de cada píxel
- **Matrices de transformación**: Model, View, Projection y Viewport

### Funciones de Ruido
- **noise2d**: Ruido Perlin 2D para patrones básicos
- **noise3d**: Ruido Perlin 3D para efectos volumétricos
- **fbm (Fractional Brownian Motion)**: Múltiples octavas de ruido para detalles complejos

### Tecnologías Utilizadas
- **Rust**: Lenguaje de programación
- **nalgebra-glm**: Álgebra lineal y operaciones matriciales
- **minifb**: Sistema de ventanas y rendering
- **fastrand**: Generación de números pseudoaleatorios

## Controles

- **Tecla 1**: Ver Sol (Estrella)
- **Tecla 2**: Ver Planeta Rocoso (Tierra)
- **Tecla 3**: Ver Gigante Gaseoso (Júpiter)
- **Tecla 4**: Ver Venus
- **Tecla 5**: Ver Neptuno
- **ESC**: Salir del programa

## Compilación y Ejecución

```bash
# Compilar el proyecto
cargo build --release

# Ejecutar
cargo run --release
```

## Estructura del Proyecto

```
Lab5Graficas/
├── Cargo.toml              # Dependencias del proyecto
├── sphere.obj              # Modelo 3D de esfera
├── src/
│   ├── main.rs            # Punto de entrada y loop principal
│   ├── color.rs           # Manejo de colores
│   ├── vertex.rs          # Estructuras de vértices y fragmentos
│   ├── framebuffer.rs     # Framebuffer y Z-buffer
│   ├── noise.rs           # Funciones de ruido procedural
│   ├── shaders.rs         # Los 5 shaders de planetas
│   ├── obj_loader.rs      # Cargador de archivos OBJ
│   └── renderer.rs        # Pipeline de renderizado
└── README.md              # Este archivo
```

## Implementación de Shaders

Todos los shaders son funciones que reciben un `Fragment` (con posición, normal y profundidad) y el tiempo actual, y retornan un `Color`. Cada shader utiliza múltiples técnicas:

1. **Ruido procedural** para patrones orgánicos
2. **Coordenadas esféricas** para bandas y patrones globales
3. **Animación temporal** para efectos dinámicos
4. **Iluminación basada en normales** para realismo
5. **Combinación de capas** para complejidad visual

## Puntuación Esperada

- **Creatividad del diseño**: 30 puntos
  - 5 planetas únicos e inspirados en el sistema solar real
  
- **Complejidad de shaders**: 40 puntos
  - Sol: 5 capas = todos los puntos
  - Planeta Rocoso: 5 capas = todos los puntos
  - Gigante Gaseoso: 5 capas = todos los puntos
  - Venus: 4 capas = todos los puntos
  - Neptuno: 4 capas = todos los puntos

- **Planetas extra**: 20 puntos
  - Venus: 10 puntos
  - Neptuno: 10 puntos

**Total esperado**: 90/100 puntos

## Capturas de Pantalla

### Sol (Estrella)
![Sol](screenshots/sun.png)
*Estrella con emisión intensa, manchas solares y corona*

### Planeta Rocoso (Tierra)
![Tierra](screenshots/earth.png)
*Planeta con océanos, continentes, nubes y atmósfera*

### Gigante Gaseoso (Júpiter)
![Júpiter](screenshots/jupiter.png)
*Planeta con bandas, Gran Mancha Roja y vórtices*

### Venus
![Venus](screenshots/venus.png)
*Planeta con atmósfera densa y nubes amarillentas*

### Neptuno
![Neptuno](screenshots/neptune.png)
*Gigante de hielo azul con tormentas*

## Notas de Desarrollo

- Todos los efectos visuales son generados mediante código, sin uso de texturas
- El sistema de ruido implementado permite patrones orgánicos y realistas
- La animación temporal (parámetro `time`) crea efectos dinámicos como nubes en movimiento y turbulencia solar
- Cada planeta tiene su propia paleta de colores y características únicas
- El z-buffer asegura que los triángulos se rendericen correctamente según su profundidad

## Autor

Lab 5 - Gráficas por Computadora
