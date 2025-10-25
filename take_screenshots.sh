#!/bin/bash

# Script para tomar screenshots de cada planeta
# Requiere que el programa esté corriendo y 'scrot' instalado

echo "=== Screenshot Helper para Lab 5 ==="
echo ""
echo "Este script te ayudará a tomar screenshots de cada planeta"
echo "Asegúrate de tener el programa corriendo en otra ventana"
echo ""
echo "Presiona Enter para continuar..."
read

planets=("sun" "earth" "jupiter" "venus" "neptune")
names=("Sol (Tecla 1)" "Tierra (Tecla 2)" "Júpiter (Tecla 3)" "Venus (Tecla 4)" "Neptuno (Tecla 5)")

for i in {0..4}; do
    echo ""
    echo "Siguiente: ${names[$i]}"
    echo "Por favor:"
    echo "  1. Enfoca la ventana del programa"
    echo "  2. Presiona la tecla $((i+1)) para mostrar ${planets[$i]}"
    echo "  3. Regresa a esta terminal y presiona Enter"
    read
    
    echo "Tomando screenshot en 3 segundos..."
    sleep 1
    echo "2..."
    sleep 1
    echo "1..."
    sleep 1
    
    # Tomar screenshot (requiere scrot)
    if command -v scrot &> /dev/null; then
        scrot -u "screenshots/${planets[$i]}.png"
        echo "✓ Screenshot guardado en screenshots/${planets[$i]}.png"
    elif command -v gnome-screenshot &> /dev/null; then
        gnome-screenshot -w -f "screenshots/${planets[$i]}.png"
        echo "✓ Screenshot guardado en screenshots/${planets[$i]}.png"
    else
        echo "⚠ No se encontró scrot o gnome-screenshot"
        echo "Por favor toma el screenshot manualmente y guárdalo como:"
        echo "  screenshots/${planets[$i]}.png"
        echo "Presiona Enter cuando hayas terminado..."
        read
    fi
done

echo ""
echo "=== ¡Listo! ==="
echo "Todos los screenshots han sido guardados en la carpeta screenshots/"
echo "Puedes cerrar el programa ahora"
