<?php

use Webman\Route;
use app\controller\IndexController;

Route::get('/', [IndexController::class, 'index']);
Route::post('/greet', [IndexController::class, 'greet']);
Route::get('/health', [IndexController::class, 'health']);
