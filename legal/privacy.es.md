# Aviso de privacidad

Última actualización: 27 de diciembre de 2026.

Kaleido no tiene cuentas, servidores ni analítica. No podemos ver lo que haces con la app, porque no se nos envía nada.

## Tus claves API

- La clave que agregas se guarda en el Llavero de tu Mac, cifrada por macOS. No se sincroniza con iCloud.
- Se envía a un solo lugar: el proveedor que elegiste, para responderte. Ajustes, Asistente muestra la dirección exacta antes de que la guardes.
- Cada clave pertenece a una dirección. Si cambias la dirección, Kaleido no envía ahí la clave anterior.
- Kaleido rechaza direcciones sin cifrado, salvo que el servidor esté en tu propia Mac, y no sigue redirecciones de otros servidores que agregues.
- Nunca recibimos, guardamos ni vemos tus claves. Puedes borrar una cuando quieras en Ajustes, Asistente.

## Qué se envía cuando responde un modelo

De forma predeterminada responde el modelo de Apple Intelligence de tu Mac y no se envía nada. Esta sección aplica solo si eliges otro proveedor en Ajustes. En ese caso, si tu Mac tiene Apple Intelligence, lo que quieres se sigue interpretando en tu Mac, y Kaleido envía a tu proveedor solo lo que necesita una respuesta o lo que no pudo interpretar. Si tu Mac no lo tiene, tu proveedor lee todo lo que pides, también las órdenes. Kaleido envía:

- tus palabras, hasta seis preguntas y respuestas recientes de la misma conversación, y la fecha y hora;
- el texto que copiaste, solo cuando preguntas por él, por ejemplo "resume lo que copié".

Si eliges Claude Code, ese mismo texto va al Claude Code instalado en tu Mac, que lo envía a Anthropic con su propia sesión. Kaleido apaga sus herramientas, así que no puede abrir tus archivos, y nunca ve su token.

Tu calendario, recordatorios, archivos, nombre, audio del micrófono y pantalla nunca se envían. El proveedor trata lo que recibe según su propia política y puede conservarlo un tiempo. Para Claude, consulta el [centro de privacidad de Anthropic](https://privacy.claude.com). Para otros servidores, lee su política antes de agregarlos.

## Qué se queda en tu Mac

- Tus ajustes, incluido el nombre con el que quieres que te llame.
- Un diario semanal que guarda qué tipo de cosa terminaste y cuándo, nunca su contenido.
- Tu calendario y recordatorios, que Kaleido lee a través de macOS y no copia a ningún otro lugar.
- Tu voz, que macOS transcribe en esta Mac. No se guarda audio.
- Las respuestas habladas, que leen las voces de tu Mac o la voz natural si la descargas. No se graba nada.
- Lo que muestran tus widgets, en un archivo que solo tu cuenta del Mac puede leer: tu día, la canción que suena, tu enfoque, tu semana y el clima. macOS dibuja los widgets con él. Se reescribe cuando algo cambia, se borra al quitar el último widget y no se envía a ningún lado.
- Tu fondo de pantalla. La imagen o el video que elijas se queda donde está; Kaleido solo guarda su ruta.
- Tu historial del portapapeles, solo si lo activas: hasta 30 textos, en memoria, que se borran al salir. Los textos que un gestor de contraseñas marca como secretos no se leen.
- Los archivos de la repisa: Kaleido recuerda dónde están hasta que sales, y no los copia ni los lee.
- Las grabaciones de pantalla, que se guardan en la carpeta "Kaleido" dentro de Películas. Tú eliges qué grabar cada vez. Llevan el sonido de tu Mac, no tu micrófono.
- El sonido de una app, solo mientras le das otro volumen o mientras Kaleido comprueba que puede hacerlo. Se reproduce de nuevo al instante y no se graba nada.
- El texto, los códigos y los colores que pides de la pantalla. macOS los lee en esta Mac, Kaleido copia el resultado y no guarda la imagen.
- El espejo de la cámara, que nunca se graba.
- El nombre y el avance de lo que tu navegador guarda en Descargas, que macOS comparte mientras dura. Kaleido no abre ni enlista tus archivos, y no guarda nada. Puedes apagarlo.
- La actividad de tus agentes de programación y el nombre de sus sesiones, que llega a Kaleido por una conexión privada dentro de tu Mac.
- Lo que pides, que el modelo de Apple Intelligence lee en esta Mac para entender qué quieres y responderte, si lo tienes activado. Kaleido no guarda copia.
- La conversación con un modelo, que vive en memoria y se olvida tras diez minutos sin preguntas o al salir.

## Otras conexiones

- La portada de una canción de Spotify se descarga de la dirección que da Spotify.
- Un enlace de Spotify, solo cuando lo pegas: Kaleido le pide a open.spotify.com su título y su imagen, y muestra la imagen desde ahí. Spotify ve esa dirección y tu dirección de internet, como cualquier sitio. El enlace, su título y la dirección de la imagen se quedan en tus ajustes hasta que los quites.
- Tus playlists y canciones de Apple Music, solo si lo permites: Kaleido se las pide a la app Música dentro de tu Mac, y no guarda nada.
- Los títulos y las direcciones de tus pestañas abiertas, solo cuando pides una pestaña o un enlace, y solo si lo permites: Kaleido los compara dentro de tu Mac y no guarda nada. El enlace que pides va a tu portapapeles.
- La imagen de un video de YouTube se descarga de YouTube. Para encontrarla, Kaleido le pide al navegador la dirección de la pestaña con ese video, solo si lo permitiste, y no guarda nada.
- Las letras, solo si las activas: al abrirlas, Kaleido envía el título, el artista y la duración de esa canción a lrclib.net, una colección comunitaria. Ese sitio también ve tu dirección de internet, como cualquier sitio. Las letras se quedan en memoria y se olvidan al salir.
- El clima, solo si escribes una ciudad en Ajustes: Kaleido envía ese nombre una vez para encontrarla: a Mapas de Apple en macOS, o a nominatim.openstreetmap.org, el buscador de OpenStreetMap, en Windows y Linux. Mientras el widget del clima está en el escritorio, o cuando lo preguntas, envía las coordenadas, redondeadas a cerca de un kilómetro, a api.met.no, el servicio del Instituto Meteorológico de Noruega. Cada uno ve tu dirección de internet, como cualquier sitio. La ciudad se queda en tus ajustes hasta que la quites, el pronóstico se queda en memoria, y en el archivo de los widgets mientras ese widget está en el escritorio, y Kaleido nunca lee tu ubicación.
- Si conectas OBS, Kaleido inicia y detiene su grabación o transmisión y lee su estado, dentro de tu Mac. La contraseña se guarda en tu Llavero. Salir en vivo espera tu sí.
- La voz natural, solo si pulsas Descargar: Kaleido toma sus archivos de huggingface.co, que ve tu dirección de internet, como cualquier sitio. Después funciona sin internet, y lo que dice nunca sale de tu Mac.
- Las versiones nuevas, solo cuando pulsas Buscar actualizaciones o activas la búsqueda diaria, que viene apagada: Kaleido le pregunta a github.com cuál es la versión más nueva y, si pulsas Actualizar, la descarga de ahí. GitHub ve tu dirección de internet, como cualquier sitio. Kaleido no dice qué versión tienes, y solo instala un archivo con su propia firma.
- El chat del canal de Twitch que escribes en Ajustes, solo mientras está en pantalla. Kaleido entra sin cuenta, así que Twitch recibe el nombre del canal y tu dirección de internet. No puede escribir. Los mensajes se quedan en memoria y se olvidan al cerrarlo.
- AirDrop envía los archivos de la repisa solo cuando lo presionas y eliges quién los recibe.
- macOS puede descargar los modelos de voz de Apple para los idiomas de los ajustes de tu Mac.
- Una búsqueda web abre Google en tu navegador, una de video abre YouTube, un lugar abre Mapas de Apple y una de música abre Spotify o Apple Music. Esos servicios reciben tu búsqueda.
- Si conectas Discord, Kaleido lee quién está en tu llamada actual y quién habla, y puede silenciarte, ensordecerte o salir de la llamada, a través de la app de Discord en tu Mac. Para obtener ese permiso intercambia un código con discord.com, con el ID de aplicación que escribiste. El permiso se guarda en tu Llavero. Los nombres de quienes están en la llamada se muestran y no se guardan.
- Preguntar a un agente de programación lo abre en tu terminal con tu pregunta. Desde ahí aplican sus propios términos.

## Permisos

Kaleido pide cada permiso cuando usas su función: calendario, recordatorios, micrófono, cámara, el sonido de otras apps, automatización de otras apps y Accesibilidad. Accesibilidad sirve para mover el puntero un pixel, de modo que las apps de chat te vean activo, y, si lo activas, para notar que mantienes la tecla Opción derecha. Las teclas que escribes nunca se guardan ni se envían. Puedes retirar cualquier permiso en Ajustes del Sistema.

## Borrar todo

- Quita tus claves en Ajustes, Asistente, y desconecta tus agentes, Discord y OBS en Ajustes, Conexiones.
- Borra las grabaciones que no quieras de la carpeta "Kaleido" dentro de Películas.
- Cierra Kaleido y borra la carpeta "Kaleido" dentro de Librería, Application Support.
- Ejecuta "defaults delete com.heykaleido.mac" en Terminal para borrar ajustes y diario.

Como no tenemos datos personales tuyos, no hay nada que podamos consultar, corregir, borrar o vender, ni datos sobre los que ejercer derechos ARCO ante nosotros. Si eso cambia algún día, primero cambiará esta página y Kaleido te preguntará.

## Contacto

Eduardo Gonzalez Gonzalez, hi@heykaleido.com.
