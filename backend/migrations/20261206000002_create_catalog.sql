-- Katalog film: genre, film, dan relasi many-to-many film ↔ genre.
CREATE TABLE genres (
    id   BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    name VARCHAR(60)     NOT NULL,
    slug VARCHAR(80)     NOT NULL,
    PRIMARY KEY (id),
    UNIQUE KEY uq_genres_name (name),
    UNIQUE KEY uq_genres_slug (slug)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE movies (
    id               BIGINT UNSIGNED   NOT NULL AUTO_INCREMENT,
    title            VARCHAR(200)      NOT NULL,
    slug             VARCHAR(220)      NOT NULL,
    synopsis         TEXT              NOT NULL,
    duration_minutes SMALLINT UNSIGNED NOT NULL,
    age_rating       ENUM('SU','13+','17+','21+') NOT NULL,
    release_date     DATE              NOT NULL,
    status           ENUM('COMING_SOON','NOW_SHOWING','ENDED') NOT NULL,
    director         VARCHAR(120)      NULL,
    cast_members     VARCHAR(500)      NULL,
    language         VARCHAR(40)       NULL,
    poster_url       VARCHAR(500)      NULL,
    backdrop_url     VARCHAR(500)      NULL,
    trailer_url      VARCHAR(500)      NULL,
    created_at       DATETIME(3)       NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    updated_at       DATETIME(3)       NOT NULL DEFAULT CURRENT_TIMESTAMP(3) ON UPDATE CURRENT_TIMESTAMP(3),
    PRIMARY KEY (id),
    UNIQUE KEY uq_movies_slug (slug),
    KEY idx_movies_status_release (status, release_date),
    FULLTEXT KEY ftx_movies_title (title),
    CONSTRAINT chk_movies_duration CHECK (duration_minutes BETWEEN 1 AND 600)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

CREATE TABLE movie_genres (
    movie_id BIGINT UNSIGNED NOT NULL,
    genre_id BIGINT UNSIGNED NOT NULL,
    PRIMARY KEY (movie_id, genre_id),
    KEY idx_movie_genres_genre (genre_id),
    CONSTRAINT fk_movie_genres_movie FOREIGN KEY (movie_id) REFERENCES movies (id) ON DELETE CASCADE,
    CONSTRAINT fk_movie_genres_genre FOREIGN KEY (genre_id) REFERENCES genres (id) ON DELETE RESTRICT
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
