# =============================================================================
# Micronaut — dev (exec:java) and prod (fat jar) from lds/java-dev.
# =============================================================================
FROM lds/java-dev:25 AS build
WORKDIR /app
COPY pom.xml .
RUN mvn -q -B dependency:go-offline || true
COPY src ./src
RUN mvn -q -B clean package -DskipTests

FROM lds/java-dev:25 AS dev
WORKDIR /app
COPY pom.xml .
RUN mvn -q -B dependency:go-offline || true
COPY src ./src
EXPOSE 8080
CMD ["mvn", "-q", "-B", "compile", "exec:java"]

FROM eclipse-temurin:21-jre-alpine AS prod
WORKDIR /app
COPY --from=build /app/target/app.jar /app/app.jar
EXPOSE 8080
CMD ["java", "-jar", "/app/app.jar"]