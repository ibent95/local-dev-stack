# =============================================================================
# Vaadin Flow (free core, Apache-2.0) on Spring Boot - dev (spring-boot:run +
# dev bundle) and prod (executable jar, production bundle) from lds/java-dev.
# Vaadin 25 needs Node.js 26 + npm for frontend builds, installed in build/dev.
# =============================================================================
FROM lds/java-dev:25 AS build
RUN apk add --no-cache nodejs-26 npm
WORKDIR /app
COPY pom.xml .
RUN mvn -q -B dependency:go-offline || true
COPY src ./src
RUN mvn -q -B clean package -DskipTests

FROM lds/java-dev:25 AS dev
RUN apk add --no-cache nodejs-26 npm
WORKDIR /app
COPY pom.xml .
RUN mvn -q -B dependency:go-offline || true
COPY src ./src
EXPOSE 8080
CMD ["mvn", "-q", "-B", "spring-boot:run"]

FROM eclipse-temurin:21-jre-alpine AS prod
WORKDIR /app
COPY --from=build /app/target/*.jar /app/app.jar
ENV JAVA_OPTS=""
EXPOSE 8080
CMD ["sh", "-c", "java $JAVA_OPTS -jar /app/app.jar"]
