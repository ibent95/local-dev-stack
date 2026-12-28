<?php

declare(strict_types=1);

namespace App\Controllers;

use App\Bootstrap\Kernel;
use App\Requests\GreetQuery;
use App\Requests\GreetRequest;
use App\Requests\RequestError;
use App\Responses\GreetResponse;
use App\Shared\AuthSession;
use App\Shared\KeycloakService;
use App\Shared\Request;
use App\Shared\Response;

/** Home page controller: GET / and the POST /greet round trip. */
final class Home
{
    private function __construct()
    {
    }

    /**
     * Render the landing page with the optional name and signed-in identity.
     *
     * @return array{0: int, 1: array<string, mixed>, 2: string}
     */
    public static function index(Kernel $services, string $page, Request $request): array
    {
        try {
            $name = (new GreetQuery($request->query))->validatedName();
        } catch (RequestError $error) {
            return Response::text($error->status, $error->getMessage());
        }
        $cookie = $services->keycloak !== null
            ? $request->cookie(KeycloakService::SESSION_COOKIE)
            : null;
        $auth = AuthSession::context($cookie, $services->keycloak, $services->cache);
        $response = GreetResponse::build($services->hostname, $name, $auth);
        $headers = ['Content-Type' => 'text/html; charset=utf-8'];
        if ($services->keycloak !== null) {
            $headers['Cache-Control'] = 'no-store';
        }
        return [200, $headers, $response->render($page)];
    }

    /**
     * Validate the form and redirect back with the name (Post/Redirect/Get).
     *
     * @return array{0: int, 1: array<string, mixed>, 2: string}
     */
    public static function greet(Request $request): array
    {
        try {
            $greet = GreetRequest::fromFields($request->form());
        } catch (RequestError $error) {
            return Response::text($error->status, $error->getMessage());
        }
        $location = '/?' . http_build_query(['name' => $greet->name()], '', '&', PHP_QUERY_RFC3986);
        return Response::empty(303, ['Location' => $location]);
    }
}
