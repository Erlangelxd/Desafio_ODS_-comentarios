# Desafío ODS El Alto · Comentarios

Aplicación web y API en Rust con Axum, PostgreSQL mediante SQLx y una interfaz HTML/CSS/JavaScript servida por el mismo contenedor.

El backend fija Rust 1.94.0 en `rust-toolchain.toml`, requerido por SQLx 0.9.1. Vercel debe usar ese toolchain al compilar; en local, Rustup lo instala automáticamente si aún no está disponible.

## Carpetas y archivos

- src/main.rs: servidor HTTP, configuración, validaciones y rutas.
- public/index.html: página principal y formulario.
- public/assets/: estilos y envío asíncrono.
- public/img/: imágenes de la organización.
- database/schema.sql: SQL aprobado para crear la tabla en Supabase.
- Dockerfile: compilación multietapa para Render.
- render.yaml: configuración de servicio Render con plan gratuito.
- .env.example: nombres y formato de variables, sin secretos.
- .agents/skills/: guías instaladas de Supabase y PostgreSQL.

## Rutas de la API

### GET /health

Responde 200 OK con ok sin consultar la base de datos.

### POST /api/comments

Envía JSON:

    {
      "author_name": "Nombre",
      "message": "Comentario de ejemplo",
      "website": ""
    }

website es el honeypot y debe permanecer vacío. El nombre acepta de 1 a 80 caracteres y el comentario de 3 a 600, medidos después de quitar espacios en los extremos. Una respuesta correcta usa 201 Created.

Si COMMENTS_ENABLED=false, responde 503 con el código comments_closed.

### GET /api/comments

Devuelve JSON ordenado del comentario más reciente al más antiguo, con desempate por ID:

- page: número de página, empieza en 1 (por defecto 1).
- limit: resultados por página, por defecto 20 y máximo 100.

Ejemplo: /api/comments?page=2&limit=10

La respuesta incluye data y pagination.has_more. Solo se listan registros aprobados.

El endpoint usa SQL parametrizado. El contenido se devuelve como texto JSON; cualquier frontend consumidor debe renderizar nombre y comentario como texto mediante textContent, nunca interpolándolo como HTML.

## Variables de entorno

- DATABASE_URL (obligatoria): conexión PostgreSQL de Supabase. Mantén el secreto en .env local o en el panel de Render, nunca en el repositorio.
- ALLOWED_ORIGIN (opcional): origen del frontend externo autorizado por CORS. Acepta una lista separada por comas. Incluye esquema y host, por ejemplo https://sitio-ejemplo.onrender.com. Si queda vacío, no se habilita CORS entre sitios; la página servida aquí sigue funcionando.
- PORT (opcional): puerto HTTP; localmente usa 3000. Render establece 10000.
- COMMENTS_ENABLED (opcional): true por defecto; usa false para pausar la recepción y mostrar el aviso en la página.

La aplicación mantiene un pool de hasta cinco conexiones y desactiva la caché de sentencias preparadas, compatible con el pooler transaccional de Supabase. El DATABASE_URL actual tiene el formato de conexión directa. En Supabase Free la conexión directa usa IPv6; si Render no puede alcanzarla, copia desde el panel de Supabase la conexión Shared Pooler en modo Session. También puedes usar Transaction Pooler; el servicio ya desactiva las sentencias preparadas que ese modo no admite.

## Probar localmente

1. Ejecuta el SQL de database/schema.sql en el SQL Editor de Supabase si aún no has creado la tabla aprobada.
2. Copia .env.example como .env y coloca tu DATABASE_URL real. No reemplaces el .env que ya tienes con una plantilla.
3. Ajusta ALLOWED_ORIGIN si un frontend externo consumirá la API.
4. Inicia el servidor con cargo run.
5. Abre http://localhost:3000. La API de la página usa la misma dirección.

Comprobaciones manuales:

    curl -i http://localhost:3000/health

    curl -i 'http://localhost:3000/api/comments?page=1&limit=10'

    curl -i -X POST http://localhost:3000/api/comments \
      -H 'Content-Type: application/json' \
      -d '{"author_name":"Ana","message":"Gracias por abrir este espacio","website":""}'

## Construir con Docker

    docker build -t desafio-ods-comentarios .
    docker run --rm -p 3000:10000 --env-file .env -e PORT=10000 desafio-ods-comentarios

Abre http://localhost:3000.

## Publicar en Render

1. Sube esta carpeta a un repositorio Git.
2. En Render, crea un Blueprint desde ese repositorio o un Web Service y selecciona Docker.
3. Para el Blueprint, confirma el servicio desafio-ods-comentarios y añade los valores solicitados:
   - DATABASE_URL: secreto de conexión de Supabase.
   - ALLOWED_ORIGIN: URL pública del frontend externo. Si solo se usa la página integrada, puedes dejarlo vacío.
   - COMMENTS_ENABLED: true.
4. Configura el health check en /health si creas el servicio manualmente.
5. Despliega y comprueba /health y /api/comments.

El servicio gratuito de Render se duerme después de 15 minutos sin tráfico y puede tardar cerca de un minuto en despertar. El plan gratuito no garantiza disponibilidad continua para una actividad con horario fijo; considera iniciar el servicio con anticipación o usar un plan siempre activo.
# Desafio_ODS_-comentarios
