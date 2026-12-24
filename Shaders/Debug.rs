subshader "WaterElala" "PatchTerrain/Water"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1 1 1;
	materialSpecular 0.6 0.6 0.6;
	materialSpecularPower 2;
	envmap true;
}

subshader "Test1" "StandardMesh/Water" 
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1 1 1;
	materialSpecular 0.6 0.6 0.6;
	materialSpecularPower 2;
	envmap true;
	twosided true;
}

subshader "Test2" "PatchTerrain/Default" 
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1 1 1;
	materialSpecular 0.6 0.6 0.6;
	materialSpecularPower 2;
	envmap true;
	twosided true;
}

subshader "DebugTest1" "StandardMesh/Default" 
{
	lighting true;
	lightingSpecular true;
	materialAmbient 1 1 1;
	materialDiffuse 1 1 1;
	materialSpecular 0.6 0.6 0.6;
	materialSpecularPower 2;
	texture "texture/brick-flat-red";
	twosided true;
}
