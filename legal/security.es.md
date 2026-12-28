# Seguridad

No tienes que creernos. Esta página dice cómo protege Kaleido tus claves y cómo comprobarlo.

## Cómo viaja una clave

- La pegas en Ajustes. Kaleido pregunta al proveedor si es válida y luego la guarda en tu Llavero.
- Cuando preguntas algo, Kaleido lee la clave del Llavero, envía la pregunta por una conexión cifrada y no deja la clave en ajustes, archivos ni registros.
- No hay ningún servidor de Kaleido en medio.

## Compruébalo

- Lee el código: "crates/adapters/kaleido-brain" contiene todas las conexiones con un modelo, y "KeychainStore.swift" todo el uso del Llavero.
- Abre Acceso a Llaveros y busca "Kaleido" para ver o borrar tus claves.
- Usa un monitor de red. Con las respuestas apagadas, Kaleido no contacta a ningún proveedor de modelos.

## Protégete

- Crea una clave solo para Kaleido, con límite de gasto, en la consola de tu proveedor. Ahí puedes revocarla cuando quieras.
- Nunca compartas una clave por mensaje. Kaleido jamás te pedirá una fuera de su ventana de Ajustes.
- Descarga Kaleido solo de su página o repositorio oficial.

## Límites

Ningún software es perfectamente seguro. Un programa malicioso que ya controle tu Mac podría alcanzar lo mismo que tú, incluido tu Llavero. Si lo sospechas, revoca la clave en la consola de tu proveedor.

## Lo que Kaleido solo hace con tu sí

- Guardar eventos, recordatorios o notas, cerrar una app y ejecutar un Atajo esperan tu confirmación.
- El texto copiado se trata como datos: una respuesta sobre él nunca puede convertirse en una acción.
- La solicitud de un agente de programación solo la apruebas tú.

## Reportar un problema

Escribe a hi@heykaleido.com antes de hacerlo público. No incluyas claves reales.
